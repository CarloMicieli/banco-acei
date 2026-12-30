// Frame statistics.

/** Milliseconds since 1970, comparable with other processes. */
export const unixMs = (): number => performance.timeOrigin + performance.now();

export interface FrameStats { fps: number; last: number; average: number; max: number }

/** Intervals between the last 120 frames. */
export class FrameTimes {
  private readonly values = new Float64Array(120);
  private count = 0;
  private previous = 0;

  /** Forget the previous frame, so that a pause does not count as a long frame. */
  reset(): void {
    this.count = this.previous = 0;
  }

  add(now: number): void {
    if (this.previous > 0) this.values[this.count++ % this.values.length] = now - this.previous;
    this.previous = now;
  }

  stats(): FrameStats {
    const n = Math.min(this.count, this.values.length);
    if (n === 0) return { fps: 0, last: 0, average: 0, max: 0 };
    let sum = 0;
    let max = 0;
    for (let i = 0; i < n; i++) {
      sum += this.values[i]!;
      max = Math.max(max, this.values[i]!);
    }
    return { fps: (1000 * n) / sum, last: this.values[(this.count - 1) % this.values.length]!, average: sum / n, max };
  }
}

const channel = new MessageChannel();
const waiting: (() => void)[] = [];
channel.port1.onmessage = () => waiting.shift()?.();

/**
 * Called from an animation frame: runs `callback` as the next task, which is after the browser's
 * own style, layout and paint work for this frame on the main thread.
 */
export function afterRendering(callback: () => void): void {
  waiting.push(callback);
  channel.port2.postMessage(null);
}
