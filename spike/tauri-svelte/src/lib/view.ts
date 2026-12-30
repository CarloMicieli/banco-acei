// The user's view of the board: zoom and pan on top of the uniform "fit to window" transform.

/** `x`, `y`: pan in board units. */
export interface View { zoom: number; x: number; y: number }
/** Board to device pixels: `px = x * scale + dx`. */
export interface Transform { scale: number; dx: number; dy: number }
interface Size { width: number; height: number }

const MIN_ZOOM = 0.25;
const MAX_ZOOM = 40;

export const resetView = (): View => ({ zoom: 1, x: 0, y: 0 });

export const fit = (board: Size, viewport: Size): number =>
  Math.min(viewport.width / board.width, viewport.height / board.height);

export function transformOf(view: View, board: Size, viewport: Size): Transform {
  const scale = fit(board, viewport) * view.zoom;
  return {
    scale,
    dx: viewport.width / 2 + (view.x - board.width / 2) * scale,
    dy: viewport.height / 2 + (view.y - board.height / 2) * scale,
  };
}

/** Zoom by `factor`, keeping the board point under the device pixel (px, py) where it is. */
export function zoomAt(view: View, factor: number, px: number, py: number, board: Size, viewport: Size): View {
  const zoom = Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, view.zoom * factor));
  const base = fit(board, viewport);
  const shift = 1 / (base * zoom) - 1 / (base * view.zoom);
  return {
    zoom,
    x: view.x + (px - viewport.width / 2) * shift,
    y: view.y + (py - viewport.height / 2) * shift,
  };
}
