# ACEI panel spikes: egui, GPUI and Tauri 2 compared

Three applications draw the same panel (Genova Rivarolo) from the same data in [`spike/shared`](https://github.com/CarloMicieli/rusty-rails/tree/spike/acei-egui/spike/shared): 1,206 symbols, 584 lines, 654 labels, 542 elements.
This report gives measurements and observations. It does not name a winner.

The code is on three branches that are not meant to be merged: [`spike/acei-egui`](https://github.com/CarloMicieli/rusty-rails/tree/spike/acei-egui/spike/egui),
[`spike/acei-gpui`](https://github.com/CarloMicieli/rusty-rails/tree/spike/acei-gpui/spike/gpui) and [`spike/acei-tauri-svelte`](https://github.com/CarloMicieli/rusty-rails/tree/spike/acei-tauri-svelte/spike/tauri-svelte).
Each has a README with build instructions. The `spike/` paths below refer to those branches.

## Screenshots

Scenario 1 (F2) at 1920 x 1080. The state reproduces the reference panel.

**egui**

![egui, scenario 1](images/acei-spikes/egui-scenario-1.png)

**GPUI**

![GPUI, scenario 1](images/acei-spikes/gpui-scenario-1.png)

**Tauri 2**

![Tauri 2, scenario 1](images/acei-spikes/tauri-svelte-scenario-1.png)

Detail of the 3840 x 2160 screenshots, 1:1 pixels, in the same order:

![egui, 4K detail](images/acei-spikes/egui-detail-4k.png)
![GPUI, 4K detail](images/acei-spikes/gpui-detail-4k.png)
![Tauri 2, 4K detail](images/acei-spikes/tauri-svelte-detail-4k.png)

<details>
<summary>Scenarios 2 and 3 (egui)</summary>

![egui, scenario 2](images/acei-spikes/egui-scenario-2.png)
![egui, scenario 3](images/acei-spikes/egui-scenario-3.png)

</details>

## Results

Median of three runs. "Panning" is the median of scenarios 1, 2 and 3 (F2, F3, F4), each redrawn every frame for 5 s.
*M* = measured, *O* = observed in the code or by eye.

| Metric | | egui | GPUI | Tauri 2 |
| --- | --- | --- | --- | --- |
| Visual fidelity | M/O | Equivalent. RMS difference from the expected picture 2.7 % (Full HD), 2.3 % (4K) | Equivalent. 3.5 %, 4.1 % | Equivalent. 2.4 %, 2.1 % |
| Full HD rendering | O | Sharp, 1:1 pixels | Sharp, 1:1 pixels | Sharp, but drawn at 200 % and reduced by the compositor |
| 4K rendering | O | Sharp, 1:1 pixels | Sharp, 1:1 pixels | As above: 6144 x 3456 drawn for 3840 x 2160 |
| Average FPS, panning, Full HD | M | 59.2 | 59.8 | 59.9 |
| Average FPS, panning, 4K | M | 58.8 | 60.0 | **27.1** |
| Average FPS, zooming, Full HD / 4K | M | 59.1 / 59.4 | 59.4 / 59.2 | 59.2 / **26.6** |
| Average frame time, panning, Full HD / 4K | M | 16.9 / 17.0 ms | 16.7 / 16.7 ms | 16.7 / 37.0 ms |
| Main-thread work per frame, panning, Full HD / 4K (1) | M | 0.6 / 0.7 ms | 3.6 / 3.8 ms | 1.6 / 7.5 ms |
| Main-thread work per frame, zooming, Full HD / 4K (1) | M | 0.5 / 0.5 ms | 4.4 / 5.2 ms | 12.4 / 14.3 ms |
| Scenario transition latency, average (2), Full HD / 4K | M | 16.2 / 16.6 ms | 16.7 / 16.9 ms | 16.3 / 36.6 ms |
| Scenario transition latency, worst (2), Full HD / 4K | M | 23.8 / 22.8 ms | 22.0 / 22.3 ms | 23.0 / 46.0 ms |
| Time to apply a state change, Full HD / 4K | M | 0.02 / 0.02 ms | 0.01 / 0.01 ms | 11.1 / 9.8 ms (includes drawing) |
| Memory (PSS, all processes), panning, Full HD / 4K | M | 104 / 95 MiB | 105 / 111 MiB | 296 / 450 MiB |
| Video memory, peak, Full HD / 4K | M | 223 / 267 MiB | 87 / 189 MiB | 599 / 2,011 MiB |
| CPU, panning (100 % = one core), Full HD / 4K | M | 7.7 / 8.1 % | 22.7 / 24.2 % | 61 / 90 % |
| CPU, zooming, Full HD / 4K | M | 9 / 10 % | 46 / 58 % | 115 / 109 % |
| CPU, idle | M | about 0 % | about 0 % | about 0 % |
| GPU, panning, Full HD / 4K (3) | M | Same as background | Same as background | 19 / 30 %, clearly above background |
| Card power, panning, Full HD / 4K (3) | M | 37 / 34 W | 34 / 35 W | 50 / 59 W |
| Start-up, from start of `main`, Full HD / 4K | M | 332 / 269 ms | 302 / 305 ms | 575 / 681 ms |
| Implementation size, with tests | M | 1,852 lines | 1,988 lines | 1,134 lines |
| Release binary | M | 25 MiB | 37 MiB | 7 MiB, plus the system's WebKitGTK |
| Rust packages in the lock file | M | 449 | 671 | 378, plus the JavaScript ones |
| SVG handling | O | Rasterised with resvg into one texture atlas; our code | Rasterised with resvg into sheets; our code | Native in the webview, then cached as bitmaps on a canvas |

1. **Not the same quantity in the three stacks**, so compare only the order of magnitude. egui excludes the wait for the display. GPUI includes any
   wait while presenting. Tauri excludes WebKit's compositor and window process, where much of its cost is; use its frame rate and CPU instead.
2. From the change request to the start of the frame after the one that shows it. With a 60 Hz display about 16.7 ms is the floor, so egui, GPUI and
   Tauri at Full HD are all at the limit of what this test can show. Time in the keyboard, the compositor and the screen is not included.
3. The whole card is measured. Other programs used 5 to 20 % before each run, so differences between egui and GPUI are not significant.

### Tauri with a WebKit workaround

`WEBKIT_FORCE_DMABUF_RENDERER=1 GDK_GL=always` changes how WebKitGTK passes frames to the window. It is unsupported and may break with an update;
the first variable alone crashes the application at start. Measured in the same series:

| | Full HD, default | Full HD, workaround | 4K, default | 4K, workaround |
| --- | --- | --- | --- | --- |
| FPS, panning | 59.9 | 60.2 | 27.1 | 49.2 |
| CPU, panning | 61 % | 46 % | 90 % | 104 % |
| Transition latency, average | 16.3 ms | 21.2 ms | 36.6 ms | 20.0 ms |
| Memory (PSS), panning | 296 MiB | 287 MiB | 450 MiB | 306 MiB |

## What the numbers say

- **Full HD:** all three hold about 60 fps, the limit of the display, and switch scenario in the next frame. They differ in resources:
  Tauri uses about 8 times the CPU of egui and 2.7 times that of GPUI, and nearly 3 times the memory of either.
- **4K:** egui and GPUI still hold about 60 fps. Tauri does not, with or without the workaround.
- **Idle:** all three use practically nothing. A real panel is idle most of the time, so the CPU figures above are the worst case.
- **Ceiling unknown for egui and GPUI:** at 60 Hz both have time to spare. This test does not show which would be faster without the limit.

## Implementation experience

| | Easy | Hard |
| --- | --- | --- |
| egui | Window, input, overlay, redraw on demand, screenshots | Image quality: exact placement of rotated symbols, atlas and zoom cache are our own code (about 640 lines). It redraws on every mouse movement |
| GPUI | Input, pacing, idle, fractional scaling, text | No coloured, rotated or mirrored SVG; images and rectangles snap to whole pixels; no group transform; thin documentation, so answers come from its source |
| Tauri 2 | Drawing: SVG, fonts and transforms were right at the first complete render; quick overlay with Svelte and Tailwind | Everything between the page and the screen: scaling, frame copies, driver variables. The application cannot fix these |

Clicking on symbols was not part of the test. In all three versions, as built, hit testing would be our own code. Tauri's alternative SVG renderer
would get it from the webview, but in the agent's preliminary tests it was slower (53 to 57 fps at Full HD, 66 ms average transition latency).

## Limits of this comparison

- **One machine:** Core i7-13700KF, RTX 5070 Ti (driver 620.73.04), Ubuntu with GNOME 50 on Wayland, 3840 x 2160 at 60 Hz, 125 % scaling. Tauri's 4K result
  depends on GTK 3 having no fractional scaling, on WebKitGTK 2.52 and on this driver. Windows and macOS use other webviews and were not tested.
- **Not a quiet machine:** a browser, an editor and a terminal were open. Runs alternated between applications, and results were mostly close over the three runs (one exception: Tauri memory at Full HD, 294 to 354 MiB).
- **Fidelity figures** compare with a Chrome rendering, which favours a browser engine for text. By eye, only antialiasing differs.
- **Missing symbols:** all three use the same stand-ins, listed in [`spike/shared/SUBSTITUTIONS.md`](https://github.com/CarloMicieli/rusty-rails/blob/spike/acei-egui/spike/shared/SUBSTITUTIONS.md). The most visible are three-light signals drawn with two
  lights and red desk buttons drawn black.
- **Not the same helper version:** egui uses resvg 0.51, GPUI 0.49.
- **egui stalls in a headless GNOME session** with vsync on. The cause was not found. It did not happen on the real display.
- **Screen off:** none of the three gets frames while the screen is blanked. That is how Wayland works, but it matters for automated tests.
- **Screenshots** come from headless sessions, not from the physical display. For Tauri they include the compositor's reduction.
- Real use by hand, live resizing and mixed-scale monitors were not tested systematically.

## Method

[`spike/shared/README.md`](https://github.com/CarloMicieli/rusty-rails/blob/spike/acei-egui/spike/shared/README.md) defines the benchmark and `spike/shared/tools/measure.py` samples CPU, memory and GPU from outside. Three alternating
repetitions per application and size on the real display on 27 December 2026, release builds, vsync on, Full HD in a 1920 x 1080 pixel window, 4K in full screen.
Each branch has its own data in `results/final/`. The other files in `results/` are the agents' preliminary runs, made under other conditions.
