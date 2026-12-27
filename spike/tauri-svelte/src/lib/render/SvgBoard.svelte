<!-- SVG renderer: the whole board as inline SVG, one <symbol> per asset, one <use> per sprite. -->
<script lang="ts">
  import { flushSync, untrack } from "svelte";
  import { FONT, symbols } from "../assets.ts";
  import { board, fit, type Sprite, type Transform } from "../board.ts";
  import type { States } from "../scenarios.ts";

  let { assets: initial }: { assets: States } = $props();
  // A deep proxy: changing one element re-renders only the <use> nodes that show it.
  const assets = $state(untrack(() => ({ ...initial })));
  const uses = new Map<string, number>();
  for (const s of board.sprites) uses.set(s.el, (uses.get(s.el) ?? 0) + 1);

  let svg: SVGSVGElement;
  let base = 1;
  let painted = board.sprites.length;

  export function resize(width: number, height: number): void {
    base = fit(board, { width, height });
    svg.style.width = `${(board.width * base) / devicePixelRatio}px`;
    svg.style.height = `${(board.height * base) / devicePixelRatio}px`;
    painted = board.sprites.length;
  }

  export function update(changed: readonly string[], next: States): void {
    for (const id of changed) {
      assets[id] = next[id]!;
      painted += uses.get(id) ?? 0;
    }
    flushSync();
  }

  export function draw(t: Transform): void {
    // At zoom 1 the picture moves by whole device pixels, to stay sharp.
    const snap = (v: number) => (t.scale === base ? Math.round(v) : v) / devicePixelRatio;
    svg.style.transform = `translate(${snap(t.dx)}px, ${snap(t.dy)}px) scale(${t.scale / base})`;
  }

  export function takePainted(): number {
    const count = painted;
    painted = 0;
    return count;
  }

  const place = (s: Sprite) => `translate(${s.x} ${s.y}) rotate(${s.rot})${s.flip ? " scale(-1 1)" : ""}`;
</script>

<svg bind:this={svg} viewBox="0 0 {board.width} {board.height}" class="absolute top-0 left-0 origin-top-left overflow-visible">
  <defs>{@html symbols()}</defs>
  {#each board.rects as r}
    <rect x={r.x} y={r.y} width={r.w} height={r.h} fill={r.color} />
  {/each}
  {#each board.lines as l}
    <line x1={l.x1} y1={l.y1} x2={l.x2} y2={l.y2} stroke={l.color} stroke-width={l.width} />
  {/each}
  {#each board.sprites as s}
    <use href="#{assets[s.el]}" x={-s.w / 2} y={-s.h / 2} width={s.w} height={s.h} transform={place(s)} />
  {/each}
  {#each board.texts as t}
    <text x={t.x} y={t.y} font-family={FONT} font-size={t.size} font-weight={t.bold ? 700 : 500} text-anchor={t.anchor}>{t.text}</text>
  {/each}
</svg>
