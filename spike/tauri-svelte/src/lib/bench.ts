// The benchmark of spike/shared/README.md.
import { resetView } from "./board.ts";
import { afterRendering, unixMs } from "./diagnostics.ts";
import type { Panel } from "./panel.ts";

interface Phase { name: string; start_unix_ms: number; end_unix_ms: number; frames: number; intervals_ms: number[]; work_ms: number[] }
interface Transition { to: number; changed_elements: number; update_ms: number; latency_ms: number }
export interface BenchResult { phases: Phase[]; transitions: Transition[] }

const frame = () => new Promise<void>((resolve) => requestAnimationFrame(() => resolve()));

/** Draw every frame for `length` ms. `step` prepares the frame; `t` is the time in the phase, in seconds. */
function run(panel: Panel, name: string, length: number, step: (t: number, now: number) => void): Promise<Phase> {
  const phase: Phase = { name, start_unix_ms: unixMs(), end_unix_ms: 0, frames: 0, intervals_ms: [], work_ms: [] };
  const start = performance.now();
  let previous = 0;
  return new Promise((resolve) => {
    const tick = () => {
      const now = performance.now();
      if (previous > 0) phase.intervals_ms.push(now - previous);
      previous = now;
      if (now - start >= length) {
        phase.end_unix_ms = unixMs();
        resolve(phase);
        return;
      }
      step((now - start) / 1000, now);
      panel.draw();
      phase.frames++;
      afterRendering(() => phase.work_ms.push(performance.now() - now));
      requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
  });
}

export async function runBenchmark(panel: Panel): Promise<BenchResult> {
  const phases: Phase[] = [];
  const transitions: Transition[] = [];
  const prepare = async (scenario: number) => {
    panel.view = resetView();
    panel.select(scenario);
    panel.draw();
    await frame();
    await frame();
  };

  await prepare(0);
  phases.push(await run(panel, "warmup", 2000, () => {}));
  for (const n of [1, 2, 3]) {
    await prepare(n - 1);
    phases.push(await run(panel, `s${n}`, 5000, (t) => {
      panel.view = { zoom: 1, x: 40 * Math.sin(Math.PI * t), y: 20 * Math.cos(Math.PI * t) };
    }));
  }
  await prepare(0);
  phases.push(await run(panel, "zoom", 5000, (t) => {
    panel.view = { zoom: 2 - Math.cos((2 * Math.PI * t) / 5), x: 0, y: 0 };
  }));

  await prepare(0);
  let pending: { transition: Transition; requested: number } | null = null;
  phases.push(await run(panel, "switch", 9000, (t, now) => {
    if (pending) {
      pending.transition.latency_ms = now - pending.requested;
      pending = null;
    }
    if (transitions.length < 30 && t * 1000 >= transitions.length * 300) {
      const next = (panel.state.current + 1) % 3;
      const changed = panel.select(next);
      const transition = { to: next + 1, changed_elements: changed, update_ms: performance.now() - now, latency_ms: 0 };
      transitions.push(transition);
      pending = { transition, requested: now };
    }
  }));

  await prepare(0);
  const idle: Phase = { name: "idle", start_unix_ms: unixMs(), end_unix_ms: 0, frames: 0, intervals_ms: [], work_ms: [] };
  await new Promise((resolve) => setTimeout(resolve, 5000));
  idle.end_unix_ms = unixMs();
  phases.push(idle);
  return { phases, transitions };
}
