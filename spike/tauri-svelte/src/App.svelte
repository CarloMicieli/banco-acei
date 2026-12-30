<script lang="ts">
  import { onMount } from "svelte";
  import { runBenchmark } from "./lib/bench.ts";
  import { board, resetView, transformOf } from "./lib/board.ts";
  import { unixMs } from "./lib/diagnostics.ts";
  import { finish, setTitle, type Options } from "./lib/host.ts";
  import { listen } from "./lib/input.ts";
  import Overlay, { type Info } from "./lib/Overlay.svelte";
  import { Panel } from "./lib/panel.ts";
  import { CanvasRenderer } from "./lib/render/canvas.ts";
  import SvgBoard from "./lib/render/SvgBoard.svelte";
  import type { ScenarioState } from "./lib/scenarios.ts";

  interface Props { options: Options; state: ScenarioState; images: Map<string, HTMLImageElement> }
  let { options, state: scenarios, images }: Props = $props();

  let surface: HTMLElement;
  let canvas = $state<HTMLCanvasElement>();
  let svgBoard = $state<SvgBoard>();
  let info = $state.raw<Info>();
  let label = $state("");

  onMount(() => {
    const panel = new Panel(svgBoard ?? new CanvasRenderer(canvas!, images, scenarios.assets), scenarios);
    const size = (w: number, h: number) => `${Math.round(w)} x ${Math.round(h)}`;
    const physical = options.displayScale / options.bufferScale;
    let overlay = false;
    let title = "";

    /** Name the scenario in the grey band under the board, or in the title when there is no band. */
    const showScenario = () => {
      const { scale, dy } = transformOf(panel.view, board, panel.viewport);
      const band = panel.viewport.height - (dy + board.height * scale);
      const { name, key } = scenarios.scenarios[scenarios.current]!;
      const inBand = band >= 24 * devicePixelRatio;
      label = inBand ? `${name} (${key})` : "";
      const next = inBand ? "ACEI panel" : `ACEI panel - ${name} (${key})`;
      if (next !== title) void setTitle((title = next));
    };
    panel.onframe = () => {
      showScenario();
      if (!overlay) return;
      const { width, height } = panel.viewport;
      info = {
        ...panel.frames.stats(), painted: panel.painted, sprites: board.sprites.length,
        physical: size(width * physical, height * physical), buffer: size(width, height),
        scenario: scenarios.scenarios[scenarios.current]!.name, renderer: options.renderer,
      };
    };

    const start = async () => {
      panel.draw();
      showScenario();
      // The next frame starts when this one is complete.
      await new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)));
      const startup_ms = unixMs() - options.startedUnixMs;
      if (!options.bench) return;
      const result = await runBenchmark(panel);
      const { width, height } = panel.viewport;
      await finish({
        app: `tauri-svelte (${options.renderer})`,
        width: Math.round(width * physical), height: Math.round(height * physical),
        buffer_width: width, buffer_height: height, startup_ms, ...result,
      });
    };
    void start();

    window.addEventListener("resize", () => { panel.measure(); panel.invalidate(); });
    if (options.bench) return; // no input: the benchmark controls the view
    listen(surface, {
      scenario: (index) => { panel.select(index); panel.invalidate(); },
      resetView: () => { panel.view = resetView(); panel.invalidate(); },
      zoom: (factor, x, y) => { panel.zoom(factor, x * devicePixelRatio, y * devicePixelRatio); panel.invalidate(); },
      pan: (dx, dy) => { panel.pan(dx * devicePixelRatio, dy * devicePixelRatio); panel.invalidate(); },
      toggleOverlay: () => {
        overlay = !overlay;
        if (!overlay) info = undefined;
        panel.setContinuous(overlay);
      },
    });
  });
</script>

<main bind:this={surface} class="relative h-screen w-screen touch-none overflow-hidden select-none" style:background={board.background}>
  {#if options.renderer === "svg"}
    <SvgBoard bind:this={svgBoard} assets={scenarios.assets} />
  {:else}
    <canvas bind:this={canvas} class="absolute inset-0 h-full w-full"></canvas>
  {/if}
  <p class="pointer-events-none absolute bottom-1 left-3 text-xs text-neutral-800">{label}</p>
  {#if info}<Overlay {info} />{/if}
</main>
