// Keyboard, wheel and drag. Also switches off the browser behaviour that would get in the way.
export interface Actions {
  scenario(index: number): void;
  toggleOverlay(): void;
  resetView(): void;
  /** Position in CSS pixels. */
  zoom(factor: number, x: number, y: number): void;
  /** Distance in CSS pixels. */
  pan(dx: number, dy: number): void;
}

export function listen(target: HTMLElement, actions: Actions): void {
  const keys: Record<string, () => void> = {
    F2: () => actions.scenario(0),
    F3: () => actions.scenario(1),
    F4: () => actions.scenario(2),
    F5: () => actions.resetView(),
    F12: () => actions.toggleOverlay(),
  };
  window.addEventListener("keydown", (event) => {
    const action = keys[event.key];
    if (!action) return;
    event.preventDefault();
    if (!event.repeat) action();
  });
  window.addEventListener("contextmenu", (event) => event.preventDefault());
  // Not passive: preventDefault also stops the webview's own Ctrl+wheel zoom.
  window.addEventListener("wheel", (event) => {
    event.preventDefault();
    const step = event.deltaMode === WheelEvent.DOM_DELTA_PIXEL ? event.deltaY : event.deltaY * 40;
    actions.zoom(Math.exp(-step * 0.0015), event.clientX, event.clientY);
  }, { passive: false });

  target.addEventListener("pointerdown", (event) => {
    if (event.button === 0) target.setPointerCapture(event.pointerId);
  });
  target.addEventListener("pointermove", (event) => {
    if (target.hasPointerCapture(event.pointerId)) actions.pan(event.movementX, event.movementY);
  });
}
