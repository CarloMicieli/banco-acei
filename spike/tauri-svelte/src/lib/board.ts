// Board data and geometry. One logical space, one uniform transform (see spike/shared/README.md).
import data from "../../../shared/board.json";

export interface Rect { x: number; y: number; w: number; h: number; color: string }
export interface Line { x1: number; y1: number; x2: number; y2: number; width: number; color: string }
export interface Sprite { el: string; x: number; y: number; w: number; h: number; rot: number; flip: boolean }
export interface Text { text: string; x: number; y: number; size: number; bold: boolean; anchor: "start" | "middle" | "end" }
export interface Board {
  width: number;
  height: number;
  background: string;
  elements: { id: string; kind: string; asset: string }[];
  rects: Rect[];
  lines: Line[];
  sprites: Sprite[];
  texts: Text[];
}

export const board = data as Board;
export { fit, resetView, transformOf, zoomAt, type Transform, type View } from "./view.ts";
