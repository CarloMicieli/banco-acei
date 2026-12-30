# ACEI panel spike: Rust + GPUI

A rendering proof of concept of the Genova Rivarolo panel on [GPUI](https://gpui.rs), the UI framework of the Zed editor.
Data, scenarios and assets come from `spike/shared`. There is no interlocking logic.

## Build and run

```sh
cd spike/gpui
cargo run --release                                   # 1920x1080 physical pixels
cargo run --release -- --size 3840x2160 --scenario 2
cargo run --release -- --fullscreen
cargo test --release
```

Needs Linux with **Wayland** and a Vulkan driver. No clang, cmake or `-dev` package beyond libxkbcommon, wayland and fontconfig was needed.
The shared data is found through the source path the program was built from; set `ACEI_SHARED` to use another directory.

Options: `--size WxH` (physical pixels), `--fullscreen`, `--scenario N`, `--bench FILE`.
With `--features screenshot` there is also `--screenshot FILE`, which draws one frame offscreen at `--size` and exits.

| Input | Action |
| --- | --- |
| F2, F3, F4 | Scenario 1, 2, 3 |
| F5 | Reset the view |
| F12 | Diagnostic overlay |
| Wheel | Zoom at the cursor (0.25 to 12) |
| Left drag | Pan |

## Which GPUI

`gpui` 0.3.0 and `gpui_platform` 0.3.0, both from crates.io; the git repository was not needed. Since this version the platform backend
is a separate crate. Direct dependencies besides these two: `resvg`, `image`, `serde`, `serde_json`, `smallvec`.

Only the `wayland` feature is on. The `x11` feature links `libxkbcommon-x11`, and this machine has only its runtime library. To try X11,
make a symlink `libxkbcommon-x11.so` to the `.so.0` file in a scratch directory, add that directory with
`RUSTFLAGS="-L ..."`, and enable `x11` in `Cargo.toml`. This was not tried.

## Architecture

| Module | Content |
| --- | --- |
| `board.rs` | Board data; view (zoom, pan) and its transform to physical pixels |
| `scenario.rs` | Scenarios resolved to one asset per element; difference between two of them |
| `assets.rs` | SVG parsing, rasterising, packing into sheets |
| `render.rs` | Everything painted on the board, bitmap cache |
| `input.rs` | Keys and wheel to commands |
| `diagnostics.rs` | Frame statistics and overlay |
| `bench.rs` | Benchmark sequence and its JSON |
| `screenshot.rs` | Offscreen screenshots (optional feature) |
| `main.rs` | Arguments, window, the one GPUI view, frame scheduling |

The view is one `div` for input and one `canvas` that paints directly on the window. GPUI's element tree and layout are not used for the board.
GPUI is an immediate-mode painter: every drawn frame issues all primitives again, about 1200 images, 2800 quads and 2100 glyphs.

- **Lines and rectangles**: GPUI rounds quads to whole pixels, which would make a 0.72 pixel line one pixel wide. So
  an edge that falls inside a pixel is drawn as an extra quad with the covered fraction as opacity. Diagonal lines are one GPUI path,
  which the GPU antialiases.
- **Sprites**: bitmaps copied one to one, see below.
- **Text**: shaped once at load. Painting places the glyphs, GPUI caches their bitmaps. Greyscale antialiasing.

### SVG loading and caching

1. Each SVG file is parsed once, at start, into a `usvg` tree.
2. GPUI's own SVG support has one colour only, and its images cannot be rotated. So `resvg` makes a bitmap for each combination of asset, size,
   rotation, flip and position inside the pixel (steps of 1/8) at the exact physical scale. Around 850 small bitmaps at the start, about 3 to 8 ms on
   8 threads. They cover **every state** the visible sprites have in any scenario.
3. The bitmaps are packed into sheets of at most 2048x2048. GPUI uploads each image separately: with one image per
   bitmap, a frame with new bitmaps took about 50 ms; with sheets about 10 to 15 ms.
4. A scenario switch only changes an index in the sprites of the changed elements. Nothing is loaded, rasterised or uploaded.
5. Panning moves by whole pixels, so the bitmaps stay valid. Sprites that come into view for the first time are rasterised then.
6. When the scale changes (zoom, window size), new bitmaps are made at once, but at most every 150 ms. In between, the last ones are
   stretched by a few percent, and font sizes are rounded to steps of about 2 %. Shortly after the last change everything is redrawn exactly.

Nothing is redrawn while nothing changes. The benchmark counted 0 frames in its idle phase, and the process used no measurable CPU time.

## What the numbers cover

- `startup_ms`: from the start of `main` until the main thread has submitted the first frame that has the right window size. Loading of the program itself is not included.
- `work_ms`: wall time on the main thread from GPUI's frame callback until control is back in its event loop. It includes the
  application's code, GPUI's scene building and sorting, encoding of the GPU commands, and the submit and present calls.
  If present has to wait for the GPU or compositor, that wait is included. It does not include GPU time.
- `update_ms`: finding the changed elements and changing their sprites.
- `latency_ms`: as in the contract. The change is applied in the frame that requests it, so it is about one refresh interval.

## Preliminary self-measurements

Made by the author of the spike with `tools/measure.py`, release build, RTX 5070 Ti. **Not on the real desktop**: its screens were blanked,
and a blanked desktop sends no frame callbacks. They were made in a private headless GNOME Shell with one virtual 3840x2160 60 Hz display at scale 1.25.
Other programs were running at the same time. Repeat them on a real display before comparing.

| | 1920x1080 | 3840x2160 |
| --- | --- | --- |
| Startup | 243 ms | 259 ms |
| Frame rate in all active phases | 60 (vsync) | 60 (vsync) |
| Work, scenarios 1 to 3, average / p99 | 3.4 / 5.5 to 7.6 ms | 3.4 / 5.2 to 7.6 ms |
| Work, zoom, average / p99 / max | 4.1 / 15.3 / 16.1 ms | 2.6 / 15.1 / 16.0 ms |
| Scenario switch, update average / max | 0.012 / 0.033 ms | 0.010 / 0.024 ms |
| Scenario switch, latency average | 16.7 ms | 16.7 ms |
| CPU, scenarios / zoom / idle (100 % = one core) | 21 / 44 / 0.2 % | 21 / 25 / 0 % |
| Memory (PSS), scenarios / after zoom | 98 / 115 MiB | 104 / 134 MiB |
| Peak GPU memory | 86 MiB | 206 MiB |

GPU utilisation (9 to 19 %) is not distinguishable from the baseline (14 to 15 %). `work_ms` varied between runs: averages for scenario 1 ranged from 1.3 to 3.7 ms.

## Screenshots

`screenshots/` contains captures of the real fullscreen window, one to one, taken in the same private headless GNOME Shell with a virtual display of
that size at scale 1.25. The offscreen renderer (`--screenshot`) gives the same pictures, with differences of at most 2 of 255 per channel.

## Limitations and compromises

- Label baselines are rounded to whole pixels by GPUI, so at Full HD a label can be up to half a pixel off vertically.
- GNOME leaves title bars to the application and GPUI draws none, so the window has no title bar there. The scenario name is in the
  band under the board (hidden while zoomed or panned) and always in the window title.
- A new window first gets a scale of 1 from GPUI, then the real one. `--size` therefore needs a second resize at start.
- While zooming, frames that renew the bitmaps take up to 16 ms of main-thread time: at the limit for 60 Hz and too slow for faster displays.
- Lamp groups next to each other are antialiased separately. The black line below them keeps the joints practically invisible.
- The painter refuses board data where a non-diagonal line follows a diagonal one of another colour, because it paints all diagonals last.
- A run of spaces in a label counts as one, as in SVG (one title of the board has double spaces).
- By default GPUI draws windows without focus at 30 frames per second. The spike switches this off.

## How hard was it

Easy: the build (47 s from scratch, plain cargo), window and input, frame scheduling, true idle, crisp fractional scaling, text.
Paths are good: exact antialiasing without multisampling.

Hard, or at least work of our own:

- Coloured, rotated or mirrored vector graphics. GPUI has nothing for them, so rasterising, caching, packing and re-rasterising are ours. This is the largest part of the spike.
- Everything is rounded to pixels, which suits an interface but not a drawing. Exact positions need the workarounds above.
- There is no transform for a group of primitives, so zoom and pan are applied to each one by the application on every frame.
- Documentation is thin. Most answers came from reading the source, and the API changes between releases: the platform crate split is an example.
