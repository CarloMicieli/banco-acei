// Canvas 2D renderer.
//
// The board is painted from the vector images into an off-screen layer at the exact device scale.
// The layer is a little larger than the viewport, so panning only copies it. It is repainted when
// the scale changes or the pan leaves the margin. A scenario switch repaints the changed sprites.
import { FONT, isTrack, TRACK_OVERLAP } from "../assets.ts";
import { board, type Line, type Rect, type Sprite, type Text, type Transform } from "../board.ts";
import type { States } from "../scenarios.ts";
import type { BoardRenderer } from "./renderer.ts";

/** Extra layer area on each side, as a share of the viewport. */
const MARGIN = 0.04;

/** Bounds in board units. */
interface Box { left: number; top: number; right: number; bottom: number }
interface SpriteItem extends Box { sprite: Sprite; asset: string; image: HTMLImageElement; a: number; b: number; c: number; d: number; joined: boolean }
interface RectItem extends Box { rect: Rect }
interface LineItem extends Box { line: Line }
interface TextItem extends Box { text: Text; font: string; align: CanvasTextAlign }

const overlaps = (a: Box, b: Box) => a.left < b.right && a.right > b.left && a.top < b.bottom && a.bottom > b.top;

function lineItem(line: Line): LineItem {
  const { x1, y1, x2, y2 } = line;
  const half = line.width / 2;
  return {
    line,
    left: Math.min(x1, x2) - half, right: Math.max(x1, x2) + half,
    top: Math.min(y1, y2) - half, bottom: Math.max(y1, y2) + half,
  };
}

/** Join neighbours whose common box is hardly larger than their own: a straight track becomes one area. */
function merge(items: readonly Box[]): Box[] {
  const size = (b: Box) => (b.right - b.left) * (b.bottom - b.top);
  const out: Box[] = [];
  for (const { left, top, right, bottom } of items) {
    const last = out.at(-1);
    if (last) {
      const both = { left: Math.min(last.left, left), top: Math.min(last.top, top), right: Math.max(last.right, right), bottom: Math.max(last.bottom, bottom) };
      if (size(both) <= 1.3 * (size(last) + (right - left) * (bottom - top))) {
        out[out.length - 1] = both;
        continue;
      }
    }
    out.push({ left, top, right, bottom });
  }
  return out;
}

function context(canvas: HTMLCanvasElement): CanvasRenderingContext2D {
  const ctx = canvas.getContext("2d", { alpha: false });
  if (!ctx) throw new Error("no 2D canvas");
  return ctx;
}

export class CanvasRenderer implements BoardRenderer {
  private readonly screen: CanvasRenderingContext2D;
  private readonly layer = context(document.createElement("canvas"));
  /** Transform the layer was painted with; null when it must be repainted. */
  private painted: Transform | null = null;
  private readonly rects: RectItem[] = board.rects.map((rect) => ({ rect, left: rect.x, top: rect.y, right: rect.x + rect.w, bottom: rect.y + rect.h }));
  private readonly lines: LineItem[] = board.lines.map(lineItem);
  private readonly sprites: SpriteItem[];
  private readonly texts: TextItem[];
  private readonly byElement = new Map<string, SpriteItem[]>();
  private readonly images: Map<string, HTMLImageElement>;
  private count = 0;

  constructor(canvas: HTMLCanvasElement, images: Map<string, HTMLImageElement>, assets: States) {
    this.screen = context(canvas);
    this.images = images;
    this.sprites = board.sprites.map((sprite) => this.spriteItem(sprite, assets));
    for (const item of this.sprites) {
      const list = this.byElement.get(item.sprite.el);
      if (list) list.push(item);
      else this.byElement.set(item.sprite.el, [item]);
    }
    // All labels are black and drawn last, so their order is free: group them by font.
    this.texts = board.texts.map((text) => this.textItem(text)).sort((a, b) => a.font.localeCompare(b.font));
  }

  resize(width: number, height: number): void {
    this.screen.canvas.width = width;
    this.screen.canvas.height = height;
    this.layer.canvas.width = width + 2 * Math.ceil(width * MARGIN);
    this.layer.canvas.height = height + 2 * Math.ceil(height * MARGIN);
    this.painted = null;
  }

  update(changed: readonly string[], assets: States): void {
    const items = changed.flatMap((id) => this.byElement.get(id) ?? []);
    for (const item of items) {
      item.asset = assets[item.sprite.el]!;
      item.image = this.image(item.asset);
    }
    if (this.painted && items.length > 0) this.repaint(items, this.painted);
  }

  draw(t: Transform): void {
    const { canvas } = this.layer;
    const marginX = (canvas.width - this.screen.canvas.width) / 2;
    const marginY = (canvas.height - this.screen.canvas.height) / 2;
    let x = 0;
    let y = 0;
    if (this.painted?.scale === t.scale) {
      // Whole pixels only: a copy at a fractional offset would blur the picture.
      x = Math.round(t.dx + marginX - this.painted.dx);
      y = Math.round(t.dy + marginY - this.painted.dy);
    }
    if (this.painted?.scale !== t.scale || Math.abs(x) > marginX || Math.abs(y) > marginY) {
      x = y = 0;
      this.painted = { scale: t.scale, dx: t.dx + marginX, dy: t.dy + marginY };
      this.paintAll(this.painted);
    }
    this.screen.drawImage(canvas, x - marginX, y - marginY);
  }

  takePainted(): number {
    const { count } = this;
    this.count = 0;
    return count;
  }

  private paintAll(t: Transform): void {
    const { width, height } = this.layer.canvas;
    const view: Box = { left: -t.dx / t.scale, top: -t.dy / t.scale, right: (width - t.dx) / t.scale, bottom: (height - t.dy) / t.scale };
    this.layer.setTransform(1, 0, 0, 1, 0, 0);
    this.layer.fillStyle = board.background;
    this.layer.fillRect(0, 0, width, height);
    this.paintArea(view, t);
  }

  /** Repaint only the areas of `items`, each with everything that shows there. */
  private repaint(items: readonly SpriteItem[], t: Transform): void {
    const ctx = this.layer;
    // Whole pixels, so that the clip has hard edges.
    const pixel = (v: number, d: number, round: (v: number) => number) => (round(v * t.scale + d) - d) / t.scale;
    for (const item of merge(items)) {
      const area: Box = {
        left: pixel(item.left, t.dx, Math.floor), top: pixel(item.top, t.dy, Math.floor),
        right: pixel(item.right, t.dx, Math.ceil), bottom: pixel(item.bottom, t.dy, Math.ceil),
      };
      ctx.save();
      ctx.setTransform(t.scale, 0, 0, t.scale, t.dx, t.dy);
      ctx.beginPath();
      ctx.rect(area.left, area.top, area.right - area.left, area.bottom - area.top);
      ctx.clip();
      this.paintArea(area, t);
      ctx.restore();
    }
  }

  private paintArea(area: Box, t: Transform): void {
    this.paintBase(area, t);
    for (const item of this.sprites) if (overlaps(item, area)) this.paintSprite(item, t);
    this.paintTexts(area, t);
  }

  private paintBase(area: Box, t: Transform): void {
    const ctx = this.layer;
    ctx.setTransform(t.scale, 0, 0, t.scale, t.dx, t.dy);
    for (const item of this.rects) {
      if (!overlaps(item, area)) continue;
      const r = item.rect;
      ctx.fillStyle = r.color;
      ctx.fillRect(r.x, r.y, r.w, r.h);
    }
    for (const item of this.lines) {
      if (!overlaps(item, area)) continue;
      const l = item.line;
      ctx.strokeStyle = l.color;
      ctx.lineWidth = l.width;
      ctx.beginPath();
      ctx.moveTo(l.x1, l.y1);
      ctx.lineTo(l.x2, l.y2);
      ctx.stroke();
    }
  }

  private paintSprite(item: SpriteItem, t: Transform): void {
    const { x, y, w, h } = item.sprite;
    const s = t.scale;
    this.layer.setTransform(item.a * s, item.b * s, item.c * s, item.d * s, x * s + t.dx, y * s + t.dy);
    if (isTrack(item.asset)) {
      const { width, height } = item.image;
      const crop = width - TRACK_OVERLAP;
      if (item.joined) this.layer.drawImage(item.image, -w / 2, -h / 2, (w * width) / crop, h);
      else this.layer.drawImage(item.image, 0, 0, crop, height, -w / 2, -h / 2, w, h);
    } else {
      this.layer.drawImage(item.image, -w / 2, -h / 2, w, h);
    }
    this.count++;
  }

  private paintTexts(area: Box, t: Transform): void {
    const ctx = this.layer;
    ctx.setTransform(t.scale, 0, 0, t.scale, t.dx, t.dy);
    ctx.fillStyle = "#000";
    let font = "";
    for (const item of this.texts) {
      if (!overlaps(item, area)) continue;
      if (item.font !== font) ctx.font = font = item.font;
      ctx.textAlign = item.align;
      ctx.fillText(item.text.text, item.text.x, item.text.y);
    }
  }

  private image(asset: string): HTMLImageElement {
    const image = this.images.get(asset);
    if (!image) throw new Error(`unknown asset: ${asset}`);
    return image;
  }

  private spriteItem(sprite: Sprite, assets: States): SpriteItem {
    const angle = (sprite.rot * Math.PI) / 180;
    const cos = Math.cos(angle);
    const sin = Math.sin(angle);
    const flip = sprite.flip ? -1 : 1;
    const ex = (Math.abs(sprite.w * cos) + Math.abs(sprite.h * sin)) / 2;
    const ey = (Math.abs(sprite.w * sin) + Math.abs(sprite.h * cos)) / 2;
    return {
      sprite,
      asset: assets[sprite.el]!,
      image: this.image(assets[sprite.el]!),
      a: cos * flip, b: sin * flip, c: -sin, d: cos,
      joined: board.sprites.some((s) => s.rot === sprite.rot && Math.hypot(s.x - sprite.x - sprite.w * cos * flip, s.y - sprite.y - sprite.w * sin * flip) < 0.1),
      left: sprite.x - ex, right: sprite.x + ex, top: sprite.y - ey, bottom: sprite.y + ey,
    };
  }

  private textItem(text: Text): TextItem {
    const font = `${text.bold ? 700 : 500} ${text.size}px ${FONT}`;
    const align: CanvasTextAlign = text.anchor === "middle" ? "center" : text.anchor;
    this.layer.font = font;
    this.layer.textAlign = align;
    const m = this.layer.measureText(text.text);
    return {
      text, font, align,
      left: text.x - m.actualBoundingBoxLeft, right: text.x + m.actualBoundingBoxRight,
      top: text.y - m.actualBoundingBoxAscent, bottom: text.y + m.actualBoundingBoxDescent,
    };
  }
}
