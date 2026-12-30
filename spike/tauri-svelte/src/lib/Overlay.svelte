<script lang="ts">
  import type { FrameStats } from "./diagnostics.ts";

  export interface Info extends FrameStats { painted: number; sprites: number; physical: string; buffer: string; scenario: string; renderer: string }
  let { info }: { info: Info } = $props();
  const ms = (v: number) => `${v.toFixed(1)} ms`;
  const rows = $derived([
    ["FPS", info.fps.toFixed(1)],
    ["Frame, last", ms(info.last)],
    ["Frame, average", ms(info.average)],
    ["Frame, max of 120", ms(info.max)],
    ["Sprites on board", info.sprites],
    ["Repainted this frame", info.painted],
    ["Physical resolution", info.physical],
    ["Rendered at", info.buffer],
    ["Scenario", info.scenario],
    ["Renderer", info.renderer],
  ]);
</script>

<dl class="pointer-events-none absolute top-3 left-3 grid grid-cols-[auto_auto] gap-x-4 rounded bg-black/80 px-3 py-2 font-mono text-xs leading-5 text-neutral-100">
  {#each rows as [name, value]}
    <dt class="text-neutral-400">{name}</dt>
    <dd class="text-right tabular-nums">{value}</dd>
  {/each}
</dl>
