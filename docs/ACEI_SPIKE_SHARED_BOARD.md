# Shared board for the ACEI UI spikes

> Copy of [`spike/shared/README.md`](https://github.com/CarloMicieli/rusty-rails/blob/spike/acei-egui/spike/shared/README.md) from the spike branches, for reference. The files and commands it describes
> are on those branches, in [`spike/shared`](https://github.com/CarloMicieli/rusty-rails/tree/spike/acei-egui/spike/shared), not on `main`. Results: [ACEI_SPIKE_COMPARISON.md](ACEI_SPIKE_COMPARISON.md).

The same data for `spike/acei-egui`, `spike/acei-gpui` and `spike/acei-tauri-svelte`. **Do not change it on one branch only.**
UI proof of concept: there is no interlocking logic here, and scenarios are arbitrary pictures.

| File | Content |
| --- | --- |
| [`board.json`](https://github.com/CarloMicieli/rusty-rails/blob/spike/acei-egui/spike/shared/board.json) | Geometry, elements, labels |
| [`scenarios.json`](https://github.com/CarloMicieli/rusty-rails/blob/spike/acei-egui/spike/shared/scenarios.json) | The three visual states |
| [`assets/*.svg`](https://github.com/CarloMicieli/rusty-rails/tree/spike/acei-egui/spike/shared/assets) | Assets derived from the catalogue in `/symbols` |
| [`fonts/`](https://github.com/CarloMicieli/rusty-rails/tree/spike/acei-egui/spike/shared/fonts) | Fira Sans Condensed Bold and Medium (SIL OFL) |
| [`SUBSTITUTIONS.md`](https://github.com/CarloMicieli/rusty-rails/blob/spike/acei-egui/spike/shared/SUBSTITUTIONS.md) | Symbols missing from the catalogue and what stands in for them |
| [`tools/`](https://github.com/CarloMicieli/rusty-rails/tree/spike/acei-egui/spike/shared/tools) | Generators, reference renderer, measuring harness |

## Coordinates

One logical space of **2664 x 1194** units, the pixels of the reference picture. Applications apply one uniform transform
(`scale = min(viewport_w / 2664, viewport_h / 1194)`, centred, then the user's zoom and pan). Nothing else depends on the resolution.

## board.json

Paint in this order, each list from first to last. The area outside the board is `background`.

1. `rects`: `x, y, w, h, color` (top-left corner)
2. `lines`: `x1, y1, x2, y2, width, color`, butt caps
3. `sprites`: `el` (element id), `x, y` (**centre**), `w, h`, `rot` (degrees, clockwise), `flip`.
   Transform: `translate(x, y) · rotate(rot) · scale(flip ? -1 : 1, 1)`, asset drawn in `[-w/2, w/2] x [-h/2, h/2]`
4. `texts`: `text`, `x, y` (anchor point **on the baseline**), `size` (font size, em), `bold` (Bold, else Medium), `anchor`; colour black

`elements` maps an element `id` to its `kind` and default `asset` (file name without `.svg`). Several sprites can show one element:
a track section is one element with many lamp groups. All assets an element can take have the same size, so a state change never moves anything.

## scenarios.json

`states` lists only the elements that differ from the default asset. Going from A to B, an element's asset is `B.states[id] ?? default`;
update only the elements where this differs from A. Scenario 1 (F2) is the default state and is shown at start.

## Assets

`tools/build_assets.py` copies the original markup, removes the tile background and the example text, and crops the `viewBox`.
Shapes, colours and proportions are untouched. `freccia-spenta` is also turned by 180 degrees, so that both arrow states point right.
Blinking symbols are not used; the catalogue defines steady light as the fallback.

## Application contract

- **F2 / F3 / F4**: scenarios. **F12**: diagnostic overlay (off at start). **Wheel**: zoom at the cursor. **Drag**: pan. **F5**: reset the view.
- The active scenario is shown discreetly outside the board (the letterbox band), or in the window title if there is no band.
- Overlay: FPS, frame time (last, average, maximum over the last 120 frames), sprites drawn, physical resolution, scenario.
- Redraw only when something changes, except while benchmarking or with the overlay open.
- Command line (environment variables `ACEI_*` with the same names are acceptable if a framework makes arguments hard):
  - `--size WxH` window content size in **physical** pixels; `--fullscreen`
  - `--scenario N` start with scenario N
  - `--bench FILE` run the benchmark below, write `FILE`, exit

## Benchmark

Continuous redraw. Sequence, with the view reset between phases:

| Phase | Length | Work |
| --- | --- | --- |
| `warmup` | 2 s | none, discarded |
| `s1`, `s2`, `s3` | 5 s each | scenario N, pan `x = 40 sin(pi t)`, `y = 20 cos(pi t)` units, every frame |
| `zoom` | 5 s | scenario 1, zoom `2 - cos(2 pi t / 5)` about the centre (1 to 3 and back) |
| `switch` | 9 s | view fixed, next scenario every 300 ms: 30 transitions, order 2, 3, 1, ... |
| `idle` | 5 s | no redraw requested |

Output:

```json
{"app": "egui", "width": 1920, "height": 1080, "startup_ms": 0,
 "phases": [{"name": "s1", "start_unix_ms": 0, "end_unix_ms": 0, "frames": 0, "intervals_ms": [], "work_ms": []}],
 "transitions": [{"to": 2, "changed_elements": 0, "update_ms": 0, "latency_ms": 0}]}
```

- `intervals_ms`: time between the start of consecutive frames. All displays used are 60 Hz, so about 16.67 is the floor under vsync.
- `work_ms`: main-thread time the application spends producing one frame. **Say in your README exactly what it covers**: it is not the same thing in the three stacks.
- `update_ms`: time to apply the state change. `latency_ms`: from the change request to the start of the first frame after the one that shows it.
- `startup_ms`: from process start (or the start of `main`; say which) to the first complete frame.

CPU, memory and GPU are measured from outside by `tools/measure.py`, the same way for all three. Use **release** builds.

## Regenerate

```sh
python3 tools/build_assets.py && python3 tools/build_board.py
python3 tools/render_reference.py 1 out.svg    # the expected picture
```
