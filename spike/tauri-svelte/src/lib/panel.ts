// The application state outside Svelte: view, scenario, and when to draw a frame.
import { board, resetView, transformOf, zoomAt, type View } from "./board.ts";
import { FrameTimes } from "./diagnostics.ts";
import type { BoardRenderer } from "./render/renderer.ts";
import type { ScenarioState } from "./scenarios.ts";

export class Panel {
  view: View = resetView();
  readonly viewport = { width: 1, height: 1 };
  readonly frames = new FrameTimes();
  /** Sprites repainted for the last frame. */
  painted = 0;
  onframe: () => void = () => {};
  private continuous = false;
  private scheduled = false;
  readonly renderer: BoardRenderer;
  readonly state: ScenarioState;

  constructor(renderer: BoardRenderer, state: ScenarioState) {
    this.renderer = renderer;
    this.state = state;
    this.measure();
  }

  /** Follow the window size, in device pixels. */
  measure(): void {
    this.viewport.width = Math.round(innerWidth * devicePixelRatio);
    this.viewport.height = Math.round(innerHeight * devicePixelRatio);
    this.renderer.resize(this.viewport.width, this.viewport.height);
  }

  /** Returns the number of elements that changed. */
  select(index: number): number {
    const changed = this.state.select(index);
    this.renderer.update(changed, this.state.assets);
    return changed.length;
  }

  zoom(factor: number, px: number, py: number): void {
    this.view = zoomAt(this.view, factor, px, py, board, this.viewport);
  }

  pan(dx: number, dy: number): void {
    const { scale } = transformOf(this.view, board, this.viewport);
    this.view = { ...this.view, x: this.view.x + dx / scale, y: this.view.y + dy / scale };
  }

  draw(): void {
    this.renderer.draw(transformOf(this.view, board, this.viewport));
    this.painted = this.renderer.takePainted();
  }

  /** Ask for one frame. Nothing runs while nobody asks. */
  invalidate(): void {
    if (this.scheduled) return;
    this.scheduled = true;
    requestAnimationFrame(() => {
      this.scheduled = false;
      this.frames.add(performance.now());
      this.draw();
      this.onframe();
      if (this.continuous) this.invalidate();
    });
  }

  /** Draw all the time (diagnostic overlay). */
  setContinuous(on: boolean): void {
    this.continuous = on;
    this.frames.reset();
    this.invalidate();
  }
}
