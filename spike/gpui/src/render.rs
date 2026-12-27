//! Paints the board. Works in physical pixels; GPUI's logical pixels appear only in the calls to it.

use crate::{
    assets::{Assets, Raster, RasterSpec, pack},
    board::{Anchor, Board, Text, Transform, parse_color},
    scenario::{AssetId, Scenarios},
};
use gpui::{
    App, Bounds, Corners, Font, FontId, FontWeight, GlyphId, Hsla, PathBuilder, Pixels, Point,
    RenderImage, SharedString, TextRun, Window, fill, font, point, px, rgb, size,
};
use smallvec::SmallVec;
use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};

pub const FONT_FAMILY: &str = "Fira Sans Condensed";

/// While the scale keeps changing, bitmaps are renewed at most this often and stretched in between.
pub const REFINE_INTERVAL: Duration = Duration::from_millis(150);

/// Bitmaps are made for positions inside a pixel in steps of 1/8, so equal sprites can share them.
const PHASE_STEPS: f32 = 8.0;
/// Fewer missing bitmaps than this are made on the main thread.
const PARALLEL_THRESHOLD: usize = 32;
/// Size at which labels are shaped; glyph positions are scaled from it.
const SHAPING_SIZE: f32 = 100.0;

struct Rect {
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    color: Hsla,
}

/// Corners of a diagonal line, all in the same winding direction.
struct Diagonal {
    corners: [(f32, f32); 4],
    color: Hsla,
}

struct Glyph {
    font: FontId,
    id: GlyphId,
    /// Offset from the anchor, in units of the font size.
    x: f32,
}

struct Label {
    x: f32,
    y: f32,
    size: f32,
    glyphs: Vec<Glyph>,
}

struct Sprite {
    x: f32,
    y: f32,
    /// Half of the diagonal: bounds the sprite in any rotation.
    radius: f32,
    /// Which size, rotation and flip; index into `shapes`.
    shape: u16,
    /// Every asset this sprite shows in some scenario, and the position of the current one.
    assets: SmallVec<[AssetId; 3]>,
    current: usize,
    /// Bitmap of each of `assets`, indices into `bitmaps`. Empty until the sprite becomes visible.
    bitmaps: SmallVec<[u32; 3]>,
}

#[derive(Clone, Copy, PartialEq)]
struct Shape {
    size: (f32, f32),
    rot: f32,
    flip: bool,
}

/// A part of a sheet, in pixels.
struct Bitmap {
    sheet: usize,
    position: (f32, f32),
    size: (f32, f32),
    /// See `Raster::offset`.
    offset: (i32, i32),
}

/// Asset, shape, and position inside the pixel in steps.
type BitmapKey = (AssetId, u16, u8, u8);

pub struct Painter {
    pub board_size: (f32, f32),
    background: Hsla,
    assets: Assets,
    rects: Vec<Rect>,
    diagonals: Vec<Diagonal>,
    labels: Vec<Label>,
    shapes: Vec<Shape>,
    sprites: Vec<Sprite>,
    /// Sprites that show each element.
    element_sprites: Vec<SmallVec<[u32; 1]>>,

    sheets: Vec<Arc<RenderImage>>,
    bitmaps: Vec<Bitmap>,
    bitmap_index: HashMap<BitmapKey, u32>,
    /// Scale the bitmaps are made for, and since when.
    raster_scale: f32,
    rastered_at: Option<Instant>,
    last_scale: Option<f32>,
}

pub struct Painted {
    pub sprites: usize,
    /// Bitmaps were stretched: paint again after `REFINE_INTERVAL` for a sharp picture.
    pub needs_refine: bool,
}

/// Physical-pixel drawing on a GPUI window.
struct Canvas<'a> {
    window: &'a mut Window,
    device_scale: f32,
    viewport: (f32, f32),
}

impl Canvas<'_> {
    fn point(&self, x: f32, y: f32) -> Point<Pixels> {
        point(px(x / self.device_scale), px(y / self.device_scale))
    }

    fn bounds(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> Bounds<Pixels> {
        Bounds::from_corners(self.point(x0, y0), self.point(x1, y1))
    }

    fn is_visible(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> bool {
        x1 > 0.0 && y1 > 0.0 && x0 < self.viewport.0 && y0 < self.viewport.1
    }

    /// GPUI rounds quads to whole pixels. Edges that fall inside a pixel are
    /// drawn as extra quads with the covered fraction as opacity.
    fn fill_rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, color: Hsla) {
        if !self.is_visible(x0, y0, x1, y1) {
            return;
        }
        for (left, right, cover_x) in pixel_spans(x0, x1) {
            for (top, bottom, cover_y) in pixel_spans(y0, y1) {
                let bounds = self.bounds(left, top, right, bottom);
                let color = color.opacity(cover_x * cover_y);
                self.window.paint_quad(fill(bounds, color));
            }
        }
    }
}

/// Splits an interval into whole pixels and partly covered edge pixels: (start, end, coverage).
fn pixel_spans(a: f32, b: f32) -> SmallVec<[(f32, f32, f32); 3]> {
    /// Less coverage than this cannot change an 8-bit colour.
    const NOTHING: f32 = 1.0 / 512.0;
    let (first, last) = (a.floor(), b.ceil());
    if last - first <= 1.0 {
        return SmallVec::from_iter([(first, last, b - a)]);
    }
    let (inner_start, inner_end) = (a.ceil(), b.floor());
    let spans = [
        (first, inner_start, inner_start - a),
        (inner_start, inner_end, 1.0),
        (inner_end, last, b - inner_end),
    ];
    let visible = |s: &(f32, f32, f32)| s.1 > s.0 && s.2 > NOTHING;
    spans.into_iter().filter(visible).collect()
}

impl Painter {
    pub fn new(
        board: &Board,
        scenarios: &Scenarios,
        initial: usize,
        assets: Assets,
        window: &Window,
    ) -> Result<Self, String> {
        let color = |hex: &str| parse_color(hex).map(|c| Hsla::from(rgb(c)));

        let mut rects = Vec::new();
        for r in &board.rects {
            rects.push(Rect {
                x0: r.x,
                y0: r.y,
                x1: r.x + r.w,
                y1: r.y + r.h,
                color: color(&r.color)?,
            });
        }
        let mut diagonals: Vec<Diagonal> = Vec::new();
        for l in &board.lines {
            let color = color(&l.color)?;
            let (dx, dy) = (l.x2 - l.x1, l.y2 - l.y1);
            let half = l.width / 2.0 / dx.hypot(dy);
            let (nx, ny) = (-dy * half, dx * half);
            if dx == 0.0 || dy == 0.0 {
                // Diagonals are painted after all other lines. That is only
                // equivalent to the board's order if no later line differs in colour.
                if diagonals.iter().any(|d| d.color != color) {
                    return Err("a line would be painted out of order".into());
                }
                rects.push(Rect {
                    x0: l.x1.min(l.x2) - nx.abs(),
                    y0: l.y1.min(l.y2) - ny.abs(),
                    x1: l.x1.max(l.x2) + nx.abs(),
                    y1: l.y1.max(l.y2) + ny.abs(),
                    color,
                });
            } else {
                diagonals.push(Diagonal {
                    corners: [
                        (l.x1 + nx, l.y1 + ny),
                        (l.x2 + nx, l.y2 + ny),
                        (l.x2 - nx, l.y2 - ny),
                        (l.x1 - nx, l.y1 - ny),
                    ],
                    color,
                });
            }
        }

        let index = board.element_index();
        let mut shapes: Vec<Shape> = Vec::new();
        let mut sprites = Vec::new();
        let mut element_sprites = vec![SmallVec::new(); board.elements.len()];
        for s in &board.sprites {
            let element = *index
                .get(s.el.as_str())
                .ok_or_else(|| format!("unknown element {}", s.el))?;
            let shape = Shape {
                size: (s.w, s.h),
                rot: s.rot,
                flip: s.flip,
            };
            let shape = shapes.iter().position(|x| *x == shape).unwrap_or_else(|| {
                shapes.push(shape);
                shapes.len() - 1
            });
            let mut assets: SmallVec<[AssetId; 3]> = SmallVec::new();
            for scenario in &scenarios.list {
                if !assets.contains(&scenario.states[element]) {
                    assets.push(scenario.states[element]);
                }
            }
            let now = scenarios.list[initial].states[element];
            let current = assets.iter().position(|a| *a == now).unwrap_or(0);
            element_sprites[element].push(sprites.len() as u32);
            sprites.push(Sprite {
                x: s.x,
                y: s.y,
                radius: s.w.hypot(s.h) / 2.0,
                shape: shape as u16,
                assets,
                current,
                bitmaps: SmallVec::new(),
            });
        }

        Ok(Self {
            board_size: (board.width, board.height),
            background: color(&board.background)?,
            assets,
            rects,
            diagonals,
            labels: board.texts.iter().map(|t| shape_label(t, window)).collect(),
            shapes,
            sprites,
            element_sprites,
            sheets: Vec::new(),
            bitmaps: Vec::new(),
            bitmap_index: HashMap::new(),
            raster_scale: 0.0,
            rastered_at: None,
            last_scale: None,
        })
    }

    /// Changes one element. Only an index changes: the bitmaps of all its states already exist.
    pub fn set_element(&mut self, element: usize, asset: AssetId) {
        for &sprite in &self.element_sprites[element] {
            let sprite = &mut self.sprites[sprite as usize];
            if let Some(position) = sprite.assets.iter().position(|a| *a == asset) {
                sprite.current = position;
            }
        }
    }

    pub fn paint(
        &mut self,
        transform: Transform,
        viewport: (f32, f32),
        window: &mut Window,
    ) -> Painted {
        if transform.scale != self.raster_scale
            && self
                .rastered_at
                .is_none_or(|at| at.elapsed() >= REFINE_INTERVAL)
        {
            for sheet in self.sheets.drain(..) {
                // Only fails for an image that was never uploaded.
                let _ = window.drop_image(sheet);
            }
            self.bitmaps.clear();
            self.bitmap_index.clear();
            for sprite in &mut self.sprites {
                sprite.bitmaps.clear();
            }
            self.raster_scale = transform.scale;
            self.rastered_at = Some(Instant::now());
        }
        let exact = transform.scale == self.raster_scale;
        let previous_scale = self.last_scale.replace(transform.scale);
        let still = previous_scale.is_none_or(|scale| scale == transform.scale);

        let device_scale = window.scale_factor();
        let mut canvas = Canvas {
            window,
            device_scale,
            viewport,
        };
        // Within a layer GPUI paints all quads, then all paths, and skips the search for overlaps.
        canvas.window.paint_layer(|window| {
            let mut canvas = Canvas { window, ..canvas };
            self.paint_static(transform, &mut canvas);
        });
        let visible: Vec<u32> = (0..self.sprites.len() as u32)
            .filter(|&i| {
                let s = &self.sprites[i as usize];
                let x = transform.origin.0 + s.x * transform.scale;
                let y = transform.origin.1 + s.y * transform.scale;
                let r = s.radius * transform.scale + 1.0;
                canvas.is_visible(x - r, y - r, x + r, y + r)
            })
            .collect();
        self.make_bitmaps(&visible);
        for &sprite in &visible {
            self.paint_sprite(
                &self.sprites[sprite as usize],
                transform,
                exact,
                &mut canvas,
            );
        }
        canvas.window.paint_layer(|window| {
            let mut canvas = Canvas { window, ..canvas };
            self.paint_labels(transform, still, &mut canvas);
        });
        Painted {
            sprites: visible.len(),
            needs_refine: !exact || !still,
        }
    }

    fn paint_static(&self, t: Transform, canvas: &mut Canvas) {
        let x = |v: f32| t.origin.0 + v * t.scale;
        let y = |v: f32| t.origin.1 + v * t.scale;
        let (width, height) = canvas.viewport;
        canvas.fill_rect(0.0, 0.0, width, height, self.background);
        for r in &self.rects {
            canvas.fill_rect(x(r.x0), y(r.y0), x(r.x1), y(r.y1), r.color);
        }
        for run in self.diagonals.chunk_by(|a, b| a.color == b.color) {
            let mut path = PathBuilder::fill();
            for d in run {
                path.add_polygon(&d.corners.map(|c| canvas.point(x(c.0), y(c.1))), true);
            }
            if let Ok(path) = path.build() {
                canvas.window.paint_path(path, run[0].color);
            }
        }
    }

    /// Whole pixel and step inside it of a sprite's centre, relative to the board's origin.
    fn place(position: f32, scale: f32) -> (i32, u8) {
        let steps = (position * scale * PHASE_STEPS).round() as i32;
        let count = PHASE_STEPS as i32;
        (steps.div_euclid(count), steps.rem_euclid(count) as u8)
    }

    /// Makes the missing bitmaps of the given sprites, for all their states.
    fn make_bitmaps(&mut self, visible: &[u32]) {
        let mut missing: Vec<RasterSpec> = Vec::new();
        for &sprite in visible {
            let sprite = &mut self.sprites[sprite as usize];
            if !sprite.bitmaps.is_empty() {
                continue;
            }
            let (_, phase_x) = Self::place(sprite.x, self.raster_scale);
            let (_, phase_y) = Self::place(sprite.y, self.raster_scale);
            for &asset in &sprite.assets {
                let next = (self.bitmaps.len() + missing.len()) as u32;
                let key = (asset, sprite.shape, phase_x, phase_y);
                let bitmap = *self.bitmap_index.entry(key).or_insert_with(|| {
                    let shape = self.shapes[sprite.shape as usize];
                    missing.push(RasterSpec {
                        asset,
                        size: (
                            shape.size.0 * self.raster_scale,
                            shape.size.1 * self.raster_scale,
                        ),
                        rot: shape.rot,
                        flip: shape.flip,
                        phase: (phase_x as f32 / PHASE_STEPS, phase_y as f32 / PHASE_STEPS),
                    });
                    next
                });
                sprite.bitmaps.push(bitmap);
            }
        }
        if missing.is_empty() {
            return;
        }
        let assets = &self.assets;
        let mut rasters: Vec<Raster> = Vec::with_capacity(missing.len());
        if missing.len() < PARALLEL_THRESHOLD {
            rasters.extend(missing.iter().map(|spec| assets.rasterise(spec)));
        } else {
            let threads = std::thread::available_parallelism().map_or(4, |n| n.get().min(8));
            let chunk = missing.len().div_ceil(threads);
            std::thread::scope(|scope| {
                let work = |specs: &'_ [RasterSpec]| {
                    let specs = specs.to_vec();
                    scope.spawn(move || specs.iter().map(|s| assets.rasterise(s)).collect())
                };
                let workers: Vec<_> = missing.chunks(chunk).map(work).collect();
                for worker in workers {
                    let made: Vec<Raster> = worker.join().expect("rasteriser thread");
                    rasters.extend(made);
                }
            });
        }
        let (sheets, cells) = pack(&rasters);
        for (raster, cell) in rasters.iter().zip(cells) {
            self.bitmaps.push(Bitmap {
                sheet: self.sheets.len() + cell.sheet,
                position: (cell.position.0 as f32, cell.position.1 as f32),
                size: (raster.size.0 as f32, raster.size.1 as f32),
                offset: raster.offset,
            });
        }
        self.sheets.extend(sheets);
    }

    fn paint_sprite(&self, sprite: &Sprite, t: Transform, exact: bool, canvas: &mut Canvas) {
        let bitmap = &self.bitmaps[sprite.bitmaps[sprite.current] as usize];
        let (pixel_x, phase_x) = Self::place(sprite.x, self.raster_scale);
        let (pixel_y, phase_y) = Self::place(sprite.y, self.raster_scale);
        let (x, y, stretch) = if exact {
            let x = t.origin.0 + (pixel_x + bitmap.offset.0) as f32;
            let y = t.origin.1 + (pixel_y + bitmap.offset.1) as f32;
            (x, y, 1.0)
        } else {
            let stretch = t.scale / self.raster_scale;
            let left = bitmap.offset.0 as f32 - phase_x as f32 / PHASE_STEPS;
            let top = bitmap.offset.1 as f32 - phase_y as f32 / PHASE_STEPS;
            let x = t.origin.0 + sprite.x * t.scale + left * stretch;
            let y = t.origin.1 + sprite.y * t.scale + top * stretch;
            (x, y, stretch)
        };
        let (w, h) = (bitmap.size.0 * stretch, bitmap.size.1 * stretch);
        let bounds = canvas.bounds(x, y, x + w, y + h);
        // Place the whole sheet so that the wanted part falls on `bounds`; GPUI cuts out the rest.
        let sheet = &self.sheets[bitmap.sheet];
        let sheet_size = sheet.size(0);
        let left = x - bitmap.position.0 * stretch;
        let top = y - bitmap.position.1 * stretch;
        let sheet_bounds = canvas.bounds(
            left,
            top,
            left + i32::from(sheet_size.width) as f32 * stretch,
            top + i32::from(sheet_size.height) as f32 * stretch,
        );
        // Fails only when the GPU atlas cannot grow; the sprite is then missing from this frame.
        let _ = canvas.window.paint_image(
            bounds,
            sheet_bounds,
            Corners::default(),
            sheet.clone(),
            0,
            false,
        );
    }

    fn paint_labels(&self, t: Transform, still: bool, canvas: &mut Canvas) {
        for label in &self.labels {
            let x = t.origin.0 + label.x * t.scale;
            let y = t.origin.1 + label.y * t.scale;
            let size = label.size * t.scale;
            let end = |glyph: Option<&Glyph>| x + glyph.map_or(0.0, |g| g.x) * size;
            let (left, right) = (end(label.glyphs.first()), end(label.glyphs.last()) + size);
            if !canvas.is_visible(left - size, y - size, right + size, y + size) {
                continue;
            }
            let font_size = if still { size } else { coarse_font_size(size) };
            for glyph in &label.glyphs {
                let origin = canvas.point(x + glyph.x * size, y);
                // Fails only when the GPU atlas cannot grow.
                let _ = canvas.window.paint_glyph(
                    origin,
                    glyph.font,
                    glyph.id,
                    px(font_size / canvas.device_scale),
                    gpui::black(),
                );
            }
        }
    }
}

/// Every new font size means new glyph bitmaps, so while the scale is moving
/// sizes are rounded to steps of about 2 %, but not finer than a quarter pixel.
fn coarse_font_size(size: f32) -> f32 {
    let step = 0.25 * (size / 8.0).max(1.0).log2().floor().exp2();
    (size / step).round() * step
}

fn label_font(bold: bool) -> Font {
    Font {
        weight: if bold {
            FontWeight::BOLD
        } else {
            FontWeight::MEDIUM
        },
        ..font(FONT_FAMILY)
    }
}

fn text_run(text: &str, bold: bool, color: Hsla) -> TextRun {
    TextRun {
        len: text.len(),
        font: label_font(bold),
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    }
}

fn shape_label(text: &Text, window: &Window) -> Label {
    // As in SVG, a run of spaces counts as one.
    let words: Vec<_> = text.text.split_whitespace().collect();
    let content = SharedString::from(words.join(" "));
    let run = text_run(&content, text.bold, gpui::black());
    let line = window
        .text_system()
        .shape_line(content, px(SHAPING_SIZE), &[run], None);
    let width = f32::from(line.width()) / SHAPING_SIZE;
    let start = match text.anchor {
        Anchor::Start => 0.0,
        Anchor::Middle => -width / 2.0,
        Anchor::End => -width,
    };
    let glyphs = line.runs.iter().flat_map(|run| {
        run.glyphs.iter().map(|glyph| Glyph {
            font: run.font_id,
            id: glyph.id,
            x: start + f32::from(glyph.position.x) / SHAPING_SIZE,
        })
    });
    Label {
        x: text.x,
        y: text.y,
        size: text.size,
        glyphs: glyphs.collect(),
    }
}

/// Paints interface text (not part of the board). Sizes and positions in logical pixels.
pub fn paint_ui_text(
    text: &str,
    origin: Point<Pixels>,
    font_size: f32,
    color: Hsla,
    window: &mut Window,
    cx: &mut App,
) {
    let run = text_run(text, false, color);
    let line = window.text_system().shape_line(
        SharedString::from(text.to_owned()),
        px(font_size),
        &[run],
        None,
    );
    let height = px(font_size * 1.3);
    let _ = line.paint(origin, height, gpui::TextAlign::Left, None, window, cx);
}

pub fn ui_rect(origin: Point<Pixels>, w: f32, h: f32, color: Hsla, window: &mut Window) {
    window.paint_quad(fill(Bounds::new(origin, size(px(w), px(h))), color));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans_cover_exactly_the_interval() {
        for (a, b) in [
            (0.0, 3.0),
            (0.25, 0.75),
            (0.25, 1.5),
            (1.75, 5.5),
            (-1.5, 2.25),
        ] {
            let spans = pixel_spans(a, b);
            let covered: f32 = spans.iter().map(|(s, e, c)| (e - s) * c).sum();
            assert!((covered - (b - a)).abs() < 1e-5, "{a}..{b}: {spans:?}");
        }
    }

    #[test]
    fn coarse_font_sizes_are_close() {
        for size in [5.1, 11.53, 60.4] {
            assert!((coarse_font_size(size) / size - 1.0).abs() < 0.03);
        }
    }

    #[test]
    fn sprites_are_placed_on_the_nearest_step() {
        assert_eq!(Painter::place(10.0, 1.0), (10, 0));
        assert_eq!(Painter::place(10.99, 1.0), (11, 0));
        assert_eq!(Painter::place(-0.25, 1.0), (-1, 6));
    }
}
