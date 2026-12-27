import assert from "node:assert/strict";
import { test } from "node:test";
import { fit, resetView, transformOf, zoomAt } from "../src/lib/view.ts";

const board = { width: 2664, height: 1194 };

test("the board fits and is centred", () => {
  const viewport = { width: 1920, height: 1080 };
  const t = transformOf(resetView(), board, viewport);
  assert.equal(t.scale, 1920 / 2664);
  assert.ok(Math.abs(t.dx) < 1e-9);
  assert.ok(Math.abs(t.dy - (1080 - 1194 * t.scale) / 2) < 1e-9);
  assert.equal(fit(board, { width: 5000, height: 597 }), 0.5);
});

test("zoom keeps the point under the cursor", () => {
  const viewport = { width: 1500, height: 900 };
  let view = { zoom: 1.3, x: 12, y: -40 };
  const [px, py] = [317, 640];
  const before = transformOf(view, board, viewport);
  view = zoomAt(view, 1.7, px, py, board, viewport);
  const after = transformOf(view, board, viewport);
  assert.ok(Math.abs((px - before.dx) / before.scale - (px - after.dx) / after.scale) < 1e-9);
  assert.ok(Math.abs((py - before.dy) / before.scale - (py - after.dy) / after.scale) < 1e-9);
});
