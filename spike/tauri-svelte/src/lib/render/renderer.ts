import type { Transform } from "../board.ts";
import type { States } from "../scenarios.ts";

/** Both renderers draw the same data; the application only knows this interface. */
export interface BoardRenderer {
  /** Viewport size in device pixels. */
  resize(width: number, height: number): void;
  /** The listed elements now show another asset. */
  update(changed: readonly string[], assets: States): void;
  draw(transform: Transform): void;
  /** Sprites repainted since the last call. */
  takePainted(): number;
}
