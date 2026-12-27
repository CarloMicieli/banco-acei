// Everything that crosses the boundary to the Rust process.
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { getCurrentWindow } from "@tauri-apps/api/window";

export interface Options {
  scenario: number;
  bench: string | null;
  renderer: "canvas" | "svg";
  /** Real display scale, for example 1.25. */
  displayScale: number;
  /** Scale the window system draws at: whole numbers only in GTK 3. */
  bufferScale: number;
  startedUnixMs: number;
}

export const options = () => invoke<Options>("options");
export const finish = (result: unknown) => invoke<void>("finish", { result: JSON.stringify(result) });
export const setTitle = (title: string) => getCurrentWindow().setTitle(title);
export const setZoom = (factor: number) => getCurrentWebview().setZoom(factor);
