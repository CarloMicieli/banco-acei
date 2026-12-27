# ACEI panel spike: Tauri 2 + Svelte 5 + TypeScript + Tailwind CSS 4

Draws the shared board of `spike/shared` in a Tauri window. A rendering proof of concept: no interlocking logic.

## Build and run

Needs Rust, Node, pnpm and the WebKitGTK 4.1 development files.

```sh
cd spike/tauri-svelte
pnpm install
pnpm release        # frontend + release binary, no installer
src-tauri/target/release/acei-tauri --size 1920x1080
```

Checks: `pnpm check` (svelte-check), `pnpm test` (Node's own runner), `cargo test --release` in `src-tauri`.

| Option | Meaning |
| --- | --- |
| `--size WxH`, `--fullscreen`, `--scenario N`, `--bench FILE` | As in `spike/shared/README.md` |
| `--renderer canvas\|svg` | Canvas 2D (default) or inline SVG |
| `--display-scale N` | Overrides the detected display scale, used to turn physical pixels into window units |

| Input | Action |
| --- | --- |
| F2, F3, F4 | Scenarios 1, 2, 3 |
| F12 | Diagnostic overlay |
| Wheel, drag, F5 | Zoom at the cursor, pan, reset the view |

The scenario name is in the grey band under the board, or in the window title when there is no band.

## Architecture

| File | Content |
| --- | --- |
| `src/lib/board.ts`, `view.ts` | Board data; fit, zoom and pan geometry |
| `src/lib/assets.ts` | SVG files and fonts |
| `src/lib/scenarios.ts` | Scenario state and the difference between two scenarios |
| `src/lib/render/canvas.ts` | Canvas 2D renderer |
| `src/lib/render/SvgBoard.svelte` | Inline SVG renderer |
| `src/lib/input.ts` | Keyboard, wheel, drag; blocks the webview's own reactions |
| `src/lib/diagnostics.ts`, `Overlay.svelte` | Frame statistics and the overlay |
| `src/lib/bench.ts` | Benchmark |
| `src/lib/panel.ts`, `src/App.svelte` | View state and frame scheduling; wiring and window chrome |
| `src/lib/host.ts`, `src-tauri/` | Boundary to Rust: options, window, result file |

**Canvas renderer.** The board is painted into an off-screen layer at the exact device scale, 4 % larger than the window on each side.
- *Pan* copies the layer, moved by whole device pixels. It is repainted only when the pan leaves the margin.
- *Zoom* repaints the whole layer from the vector images on every frame, so it is never a stretched bitmap.
- *Scenario switch* repaints the areas of the changed sprites, with whatever overlaps them. The rest of the layer is untouched.
- *Idle*: no animation frame is requested.

**SVG renderer.** One `<symbol>` per asset, one `<use>` per sprite. Svelte updates only the `href` of the changed ones. Zoom and pan are a CSS transform.

**SVG loading.** The markup is bundled as text. At start each file becomes one `<img>` (canvas) or one `<symbol>` (SVG renderer) and is
kept; nothing is loaded again. There is no bitmap cache per symbol: WebKit draws the vector image directly at any scale and angle.

**Lamp groups.** Two antialiased edges in the same place let a trace of the background through. In the canvas renderer, a `cdb-*` image
therefore shows one more SVG unit of its own black strip on the right, used only where another group follows and covers it. Track ends do not change.

## What the numbers mean

- `work_ms`: from the start of the animation frame callback to the first task after WebKit's rendering update. It covers our JavaScript
  **and** WebKit's style, layout and paint work on the main thread of the web process. It does **not** cover WebKit's compositor thread,
  the UI process that puts the picture in the window, or the GPU. At 4K those are the bottleneck, so `work_ms` alone is misleading here.
- `update_ms`: scenario difference plus the repaint of the changed areas (canvas), or plus Svelte's DOM update (SVG, without layout and paint).
- `latency_ms`: from the start of the frame that applies the change to the start of the next one.
- `startup_ms`: from the start of `main` to the start of the second frame after the first drawing. Process loading before `main` is not included.
- **WebKit's clock has a resolution of 1 ms.** Single values are whole milliseconds and p99 is coarse. Averages over hundreds of frames are usable;
  averages below 1 ms only say "less than 1 ms".

## Preliminary self-measurements

Measured by the author of this spike with `spike/shared/tools/measure.py`; other work was running on the machine at times, so repeat them.
RTX 5070 Ti, WebKitGTK 2.52.6, scale 1.25, in a **private headless GNOME Shell with a virtual 3840x2160@60 monitor**, not on the real displays (see below).
Full data in `results/`.

| | Canvas (default) | Canvas + DMABUF variables | SVG |
| --- | ---: | ---: | ---: |
| **1920x1080**: fps in s1 / zoom / switch | 60 / 59 / 60 | 60 / 59 / 60 | 55 / 57 / 53 |
| `work_ms` average in s1 / zoom | 1.2 / 12.7 | 1.0 / 12.5 | 8.6 / 6.3 |
| CPU in s1 / zoom (100 % = one core) | 56 / 113 % | 37 / 87 % | 191 / 156 % |
| `update_ms` / `latency_ms` average | 10.6 / 17.0 | 15.1 / 18.7 | 2.7 / 66.3 |
| Memory (PSS) in s1 | 288 MiB | 275 MiB | 290 MiB |
| **3840x2160**: fps in s1 / zoom / switch | **30 / 31 / 31** | 48 / 48 / 49 | 31 / 26 / 23 |
| `work_ms` average in s1 / zoom | 4.5 / 15.7 | 0.7 / 13.7 | 10.3 / 9.4 |
| CPU in s1 / zoom | 91 / 130 % | 102 / 164 % | 160 / 140 % |
| `update_ms` / `latency_ms` average | 9.8 / 31.9 | 8.5 / 20.1 | 6.7 / 207.9 |
| Memory (PSS) in s1 | 437 MiB | 296 MiB | 436 MiB |

Idle uses about 0 % CPU in all cases. `startup_ms` is about 0.5 s.

**Why canvas is the default.** Both renderers look the same. The SVG version is less code and more idiomatic, but WebKit repaints for a long
time after a switch (66 ms at Full HD, 208 ms at 4K) and uses about three times the CPU while panning at Full HD. The SVG runs were made before the lamp-group fix, which does not touch that renderer.

## WebKitGTK on this system

**4K does not reach 60 fps.** There are two causes, both outside this application:

1. *GTK 3 has no fractional scaling.* At 125 % the window is drawn at 200 % and the compositor shrinks it: 3072x1728 pixels for a "1920x1080"
   window, 6144x3456 for 4K. That is 2.56 times the pixels. The result is clean but resampled, not one-to-one. The overlay shows both sizes.
2. *The last step runs on the CPU.* By default the UI process copies every finished frame into the window with cairo (seen in stack samples). Its cost grows with the window size.

**Workaround, off by default:**

```sh
WEBKIT_FORCE_DMABUF_RENDERER=1 GDK_GL=always src-tauri/target/release/acei-tauri --fullscreen
```

This raises 4K from about 30 to 48 fps with an identical picture. Both variables are needed: with only the first one, the application stopped at start
with "Error 71 (Protocol error) dispatching to Wayland display". The pair is not a supported configuration and was not tested on a real display.

**Is it GPU accelerated?** Partly. The web process uses the GPU (about 0.6 GiB of video memory at Full HD, 1.5 GiB at 4K, whole process tree), but the default path ends
with the CPU copy above. It is not proven that the canvas itself is rasterised on the GPU: `WEBKIT_SKIA_ENABLE_CPU_RENDERING=1` made no clear difference.

**No frames on a blanked screen.** WebKit draws its next frame only after the compositor has shown the last one. With the displays asleep the application stops after
one frame and `--bench` never ends. The desktop was blanked during this work, hence the headless session. Wake the screen before measuring.

## Limitations and compromises

- Nothing was checked on the real displays or by hand. Keys, wheel, Ctrl+wheel, drag and right click were tested with synthetic events in the headless session.
- GTK does not tell the real scale. It is computed from the first mode in `/sys/class/drm` and the size of the first monitor. This assumes the preferred
  mode is in use and all monitors have the same scale; otherwise use `--display-scale`.
- WebKitGTK also multiplies the pixel ratio by the desktop text size. The application cancels this with the webview zoom (checked with a factor of 1.05).
- TypeScript is 6.0, not 7: with 7, svelte-check needs the additional package `@sveltejs/ts-content-mapper`, which is not approved.
- After a partial repaint some antialiased pixels differ from a full repaint by an amount that is not visible (RMSE 0.0001 to 0.0002 of full scale).
- Pan moves by whole rendered pixels.
- The result file has three additions: `buffer_width`, `buffer_height`, and the renderer in `app`.

## Screenshots

`screenshots/` holds the output of the release build with `--fullscreen` on virtual monitors of 1920x1080 and 3840x2160 at scale 1.25, captured by the headless
compositor. They include its reduction from the 200 % buffer, so they are what the display would show.

## How hard was it?

Easy: the board itself. SVG, fonts, transforms and text placement work as in a browser, and the first complete picture already matched the reference. Tailwind and Svelte made the
overlay trivial. Tauri needs about 200 lines of Rust.

Hard: everything between the page and the screen. Finding out why no frames arrived, the real display scale, the CPU copy and the DMABUF variables took more time than the renderer.
None of it can be fixed in the application, and it can change with each WebKitGTK or driver version. Canvas 2D also needs its own dirty-area logic: one clip path
with all changed areas took 66 ms per switch, one small clip per area takes 17 ms.
