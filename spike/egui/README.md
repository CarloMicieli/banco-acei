# ACEI panel spike: egui + eframe

A rendering proof of concept: the Genova Rivarolo panel from `../shared`, drawn with Rust, egui 0.38 and eframe (wgpu, Vulkan on Linux).
There is no interlocking logic. The contract is in [`../shared/README.md`](../shared/README.md).

## Build and run

```sh
cd spike/egui
cargo build --release
target/release/acei-egui --size 1920x1080
cargo test --release
```

Needs Rust 1.95 or later. The data is read at start from `../shared`, relative to the source directory; set `ACEI_SHARED` to use another place.

| Option | |
| --- | --- |
| `--size WxH`, `--fullscreen`, `--scenario N`, `--bench FILE` | As in the contract |
| `--no-vsync` | Extra: present without waiting for the display |
| `--screenshot FILE`, `--delay S` | Extra: save the window's own framebuffer after S seconds (default 1), then exit |
| `--zoom Z`, `--pan X,Y`, `--overlay` | Extra: initial state |

`ACEI_LOG=1` prints the graphics adapter and every atlas that is made.

Keys: F2, F3, F4 scenarios; F5 reset view; F12 overlay. Wheel: zoom at the cursor (0.5 to 8 times). Drag with the left button: pan.

## Modules

| File | Content |
| --- | --- |
| `board.rs` | Types of `board.json`, neighbouring lamp groups |
| `scenarios.rs` | States, and the precomputed differences between them |
| `assets.rs` | SVG parsing, label outlines, rasterising one picture |
| `scene.rs` | Board + assets + scenarios as a flat list of items to draw |
| `atlas.rs` | Texture atlases and their cache |
| `render.rs` | View transform, meshes |
| `input.rs`, `diagnostics.rs`, `bench.rs` | Input, F12 overlay, benchmark |
| `app.rs`, `main.rs` | Frame loop, command line |

## Rendering

egui has no scene graph: the application sends the complete picture in every frame it draws. Here a frame is **two meshes**:

1. Rectangles and lines. Each is a 4 x 4 grid of vertices whose opacity is the share of the pixel covered. This is exact for horizontal
   and vertical lines, also below one pixel. egui's own shapes are not used: they round rectangles to pixels and fade thin lines differently.
2. Sprites, then labels: one textured rectangle each, all from one atlas texture. Items outside the window are skipped.

The mesh buffers are reused. egui copies them once more and uploads them (about 17 000 vertices), which cannot be avoided without a custom wgpu
paint callback. It was not worth it here.

**Scenario switch**: the list of changed elements between each pair of scenarios is computed at start. A switch writes one index for each sprite of
those elements. No file, SVG, raster or texture is touched, and nothing is allocated: the atlas already holds every asset an element can take.

**Idle**: no repaint is requested.

## SVG loading and caching

- Each SVG is parsed once (usvg). Each different label is shaped once with the shared fonts and becomes outlines, drawn like an SVG.
  egui's own text would need a new layout and new glyphs at each zoom step. It is used only for the overlay and the scenario name.
- For the resting view, resvg draws an **exact atlas**: each picture is made for the real pixel scale, its rotation, and its position inside the
  pixel (in quarters), then drawn 1:1. About 1200 pictures: 3 to 10 ms.
- While the scale changes, atlases from a **ladder** of scales (factor 1.41) are drawn slightly reduced. 120 ms after the last change, the exact atlas
  replaces them. All but the first atlas are made on a background thread. The six most recent are kept, so going back to the full view costs nothing.
- **Seams**: a lamp group that has a neighbour is drawn up to one pixel longer on that side, using the strip that continues in the original SVG.
  Without this, two antialiased edges in the same pixel let the background through.

## Measurements

**Preliminary self-measurements** with `../shared/tools/measure.py`, on the GNOME 50 Wayland session at 125 % (RTX 5070 Ti, 60 Hz), while other
programs used the machine. The complete data is in `results/`. F2, F3, F4 are phases `s1`, `s2`, `s3`.

| | Phase | FPS | Interval avg / p99 / max (ms) | Work avg / p99 / max (ms) | CPU (% of a core) | PSS (MiB) |
| --- | --- | --- | --- | --- | --- | --- |
| 1920 x 1080 | `s1` | 59.8 | 16.72 / 25.63 / 26.09 | 0.45 / 1.14 / 1.17 | 5.5 | 103 |
| 1920 x 1080 | `s2` | 59.5 | 16.78 / 25.35 / 31.30 | 0.33 / 0.73 / 0.77 | 4.1 | 103 |
| 1920 x 1080 | `s3` | 57.5 | 17.41 / 42.37 / 82.85 | 0.43 / 0.81 / 1.75 | 4.8 | 103 |
| 1920 x 1080 | `zoom` | 59.8 | 16.72 / 22.72 / 34.18 | 0.28 / 0.54 / 1.07 | 4.7 | 107 |
| 1920 x 1080 | `switch` | 59.8 | 16.73 / 24.17 / 32.77 | 0.33 / 0.52 / 0.62 | 4.4 | 108 |
| 1920 x 1080 | `idle` | 0.4 | 16.69 / 16.69 / 16.69 | 0.22 / 0.24 / 0.24 | 0.2 | 108 |
| 3840 x 2160 | `s1` | 58.5 | 17.06 / 26.05 / 35.34 | 0.67 / 1.25 / 1.37 | 8.5 | 95 |
| 3840 x 2160 | `s2` | 58.6 | 17.06 / 26.27 / 28.54 | 0.62 / 1.22 / 1.22 | 7.5 | 95 |
| 3840 x 2160 | `s3` | 58.4 | 17.13 / 27.93 / 32.60 | 0.62 / 1.15 / 1.23 | 7.9 | 96 |
| 3840 x 2160 | `zoom` | 58.4 | 17.09 / 27.68 / 36.10 | 0.52 / 1.23 / 3.95 | 10.2 | 103 |
| 3840 x 2160 | `switch` | 58.9 | 16.98 / 27.99 / 32.81 | 0.60 / 1.08 / 1.31 | 7.3 | 106 |
| 3840 x 2160 | `idle` | 0.4 | 16.65 / 16.65 / 16.65 | 0.72 / 0.80 / 0.80 | 0.0 | 106 |

| | Start-up (ms) | Scenario update avg / max (ms) | Latency avg / max (ms) | Peak video memory (MiB) |
| --- | --- | --- | --- | --- |
| 1920 x 1080 | 334 | 0.013 / 0.093 | 16.1 / 32.8 | 223 |
| 3840 x 2160 | 240 | 0.019 / 0.031 | 16.1 / 22.9 | 267 |

- `work_ms` is eframe's `cpu_usage`: main-thread time from the start of the frame to its end. It covers input, the application's code, egui's pass and
  tessellation, texture and buffer upload, wgpu command encoding, submission and present. It leaves out the wait in `get_current_texture`.
  It does not include GPU time or the background rasteriser.
- `startup_ms` runs from the start of `main` to the start of the frame after the first complete one, so it includes one wait for the display.
  With `--size` it also includes a window resize (see below).
- `latency_ms` ends at the start of the next frame, as the contract says. It is one display interval, not the time until light leaves the screen.
- `idle` has 2 frames: the one that enters the phase, and one more that egui makes by itself.

## Checks

- Compared with the browser renderings of the shared data, at both sizes and in all scenarios, by eye on enlarged crops and with an image
  difference (grey, slightly blurred). What remains is the scenario name in the band and text antialiasing: the browser uses hinting and
  colour subpixels, this program neither. At 1920 x 1080 the smallest labels are therefore a little softer.
- F2 to F5, F12, wheel and drag were tested with injected input events in a private headless GNOME Shell. F3 and F4 give the
  same picture as starting with that scenario (at most 1 of 255 levels apart).
- `screenshots/`: framebuffer of the application at the real pixel sizes, taken with `--screenshot --no-vsync` in the same headless GNOME Shell
  (virtual 3840 x 2160 display, scale 1.25). 1920 x 1080 is a window, 3840 x 2160 is full screen.

## Limitations and compromises

- eframe redraws on every mouse movement over the window, also when nothing changes. It has no switch for it. With the pointer still, there is no redraw.
- At rest, panning moves by whole pixels, so that pictures stay sharp. During a zoom, pictures are slightly softer until the exact atlas is ready.
- Above 2.5 pixels per unit, positions are rounded to whole pixels (at most half a pixel off).
- A window cannot be created with a physical size on Wayland, because the scale is known only later. The program resizes it in the first frames,
  which costs start-up time. A size larger than the display allows is refused by the compositor: use `--fullscreen` for 3840 x 2160.
- In the headless GNOME Shell, with vsync on, the compositor sometimes stopped sending frame callbacks and the program waited. `--no-vsync` avoided it.
  It did not happen in the two benchmark runs on the real desktop. The cause was not found.
- The scenario name is in the band below the board. If that band is under 32 pixels high, it is in the window title.
- Most of the memory belongs to wgpu, the Vulkan driver and egui, not to the board (estimate from the atlas sizes, not profiled).
- Tested only on Linux with an NVIDIA card.

## How hard was it

**Easy**: window, input, overlay, redraw on demand, screenshots, high-DPI. One language and one process. The state change is trivial, because the program
owns all its data. Tests of input need no window.

**Hard**: everything about image quality. egui does not draw SVG with rotation at exact pixel positions, so atlas, sub-pixel positions, seams, line
antialiasing and the zoom cache are written by hand (`assets.rs`, `atlas.rs`, `render.rs`: about 640 lines). A browser gives this for free.
For interactive controls, hit testing on rotated symbols would also be our own code.
The egui API changes with almost every release, so upgrades need work.
