//! Drawing: the view transform, and the two meshes (rectangles and lines; pictures) that make up a frame.

use std::sync::Arc;

use egui::{
    Color32, Context, Mesh, Painter, Pos2, Shape,
    epaint::{Vertex, WHITE_UV},
};

use crate::{
    atlas::{AtlasCache, Fit},
    board::Board,
    scene::Scene,
};

pub const MIN_ZOOM: f32 = 0.5;
pub const MAX_ZOOM: f32 = 8.0;

/// The user's zoom and pan (physical pixels) on top of the "fit in the window" transform.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct View {
    pub zoom: f32,
    pub pan: [f32; 2],
}

impl Default for View {
    fn default() -> Self {
        Self { zoom: 1.0, pan: [0.0; 2] }
    }
}

impl View {
    /// Zoom by `factor`, keeping the board point under `cursor` in place. Everything in physical pixels.
    pub fn zoom_at(&mut self, factor: f32, cursor: [f32; 2], viewport: [f32; 2]) {
        let zoom = (self.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
        let factor = zoom / self.zoom;
        for i in 0..2 {
            let from_centre = cursor[i] - viewport[i] / 2.0;
            self.pan[i] = from_centre - (from_centre - self.pan[i]) * factor;
        }
        self.zoom = zoom;
    }
}

/// Pixels per board unit when the board fits the window.
pub fn fit_scale(board: [f32; 2], viewport: [f32; 2]) -> f32 {
    (viewport[0] / board[0]).min(viewport[1] / board[1])
}

/// A rectangle or line: centre, unit vector along it, half length and half width. In board units.
struct Bar {
    centre: [f32; 2],
    direction: [f32; 2],
    half: [f32; 2],
    color: Color32,
}

pub struct Renderer {
    size: [f32; 2],
    pub background: Color32,
    bars: Vec<Bar>,
    // Reused every frame. egui has dropped its reference by then, so `Arc::make_mut` does not copy.
    bar_mesh: Arc<Mesh>,
    picture_mesh: Arc<Mesh>,
}

pub struct FrameInfo {
    pub sprites: usize,
    pub labels: usize,
}

impl Renderer {
    pub fn new(board: &Board) -> Result<Self, String> {
        let color = |hex: &str| Color32::from_hex(hex).map_err(|_| format!("bad colour {hex}"));
        let mut bars = Vec::new();
        for r in &board.rects {
            bars.push(Bar {
                centre: [r.x + r.w / 2.0, r.y + r.h / 2.0],
                direction: [1.0, 0.0],
                half: [r.w / 2.0, r.h / 2.0],
                color: color(&r.color)?,
            });
        }
        for l in &board.lines {
            let (dx, dy) = (l.x2 - l.x1, l.y2 - l.y1);
            let length = dx.hypot(dy);
            bars.push(Bar {
                centre: [(l.x1 + l.x2) / 2.0, (l.y1 + l.y2) / 2.0],
                direction: [dx / length, dy / length],
                half: [length / 2.0, l.width / 2.0],
                color: color(&l.color)?,
            });
        }
        Ok(Self {
            size: [board.width, board.height],
            background: color(&board.background)?,
            bars,
            bar_mesh: Default::default(),
            picture_mesh: Default::default(),
        })
    }

    pub fn paint(
        &mut self,
        painter: &Painter,
        scene: &Scene,
        atlases: &mut AtlasCache,
        slots: &[usize],
        view: View,
        viewport: [f32; 2],
    ) -> Result<FrameInfo, String> {
        let ctx: &Context = painter.ctx();
        let ppp = ctx.pixels_per_point();
        let scale = fit_scale(self.size, viewport) * view.zoom;
        let centred = [0, 1].map(|i| (viewport[i] - self.size[i] * scale) / 2.0);
        let wanted = Fit::Exact(scale, centred.map(|v| v - v.floor()));
        let atlas = atlases.get(wanted, ctx)?;
        let exact = atlas.fit == wanted;
        // With an exact atlas the board moves by whole pixels, so that pictures stay on the pixel grid.
        let origin = [0, 1].map(|i| centred[i] + if exact { view.pan[i].round() } else { view.pan[i] });
        let origin_pixel = origin.map(f32::floor);

        let mesh = Arc::make_mut(&mut self.bar_mesh);
        mesh.clear();
        for bar in &self.bars {
            add_bar(mesh, bar, scale, origin, viewport, ppp);
        }

        let mesh = Arc::make_mut(&mut self.picture_mesh);
        mesh.clear();
        mesh.texture_id = atlas.texture.id();
        let ratio = if exact { 1.0 } else { scale / atlas.fit.scale() };
        let mut info = FrameInfo { sprites: 0, labels: 0 };
        for (i, (item, &slot)) in scene.items.iter().zip(slots).enumerate() {
            let entry = &atlas.entries[atlas.slot_entries[slot] as usize];
            let anchor = if exact {
                let p = atlas.item_pixels[i];
                [origin_pixel[0] + p[0], origin_pixel[1] + p[1]]
            } else {
                [origin[0] + item.x * scale, origin[1] + item.y * scale]
            };
            let min = [anchor[0] + entry.offset[0] * ratio, anchor[1] + entry.offset[1] * ratio];
            let max = [min[0] + entry.size[0] * ratio, min[1] + entry.size[1] * ratio];
            if max[0] < 0.0 || max[1] < 0.0 || min[0] > viewport[0] || min[1] > viewport[1] {
                continue;
            }
            let rect = egui::Rect::from_min_max(point(min, ppp), point(max, ppp));
            mesh.add_rect_with_uv(rect, entry.uv, Color32::WHITE);
            if scene.is_label(i) { info.labels += 1 } else { info.sprites += 1 }
        }

        painter.add(Shape::Mesh(self.bar_mesh.clone()));
        painter.add(Shape::Mesh(self.picture_mesh.clone()));
        Ok(info)
    }
}

fn point(px: [f32; 2], ppp: f32) -> Pos2 {
    Pos2::new(px[0] / ppp, px[1] / ppp)
}

/// Add an antialiased bar. The opacity across it is the share of a pixel it covers, as an SVG renderer
/// computes it: exact for horizontal and vertical bars, also for those thinner than a pixel.
fn add_bar(mesh: &mut Mesh, bar: &Bar, scale: f32, origin: [f32; 2], viewport: [f32; 2], ppp: f32) {
    let [c, s] = bar.direction;
    let centre = [0, 1].map(|i| origin[i] + bar.centre[i] * scale);
    let half = bar.half.map(|h| h * scale);
    let reach = [half[0] * c.abs() + half[1] * s.abs() + 1.0, half[0] * s.abs() + half[1] * c.abs() + 1.0];
    if (0..2).any(|i| centre[i] + reach[i] < 0.0 || centre[i] - reach[i] > viewport[i]) {
        return;
    }
    // Position and opacity of the profile's four corners along each axis.
    let profile = half.map(|h| {
        let (inner, outer, peak) = ((h - 0.5).abs(), h + 0.5, (2.0 * h).min(1.0));
        ([-outer, -inner, inner, outer], [0.0, peak, peak, 0.0])
    });
    let first = mesh.vertices.len() as u32;
    for (u, cover_u) in profile[0].0.into_iter().zip(profile[0].1) {
        for (v, cover_v) in profile[1].0.into_iter().zip(profile[1].1) {
            mesh.vertices.push(Vertex {
                pos: point([centre[0] + u * c - v * s, centre[1] + u * s + v * c], ppp),
                uv: WHITE_UV,
                color: bar.color.gamma_multiply(cover_u * cover_v),
            });
        }
    }
    for column in 0..3 {
        for row in 0..3 {
            let a = first + column * 4 + row;
            mesh.indices.extend([a, a + 1, a + 4, a + 1, a + 4, a + 5]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_keeps_the_point_under_the_cursor() {
        let (board, viewport, cursor) = ([2664.0, 1194.0], [1920.0, 1080.0], [300.0, 700.0]);
        let to_board = |v: &View| {
            let scale = fit_scale(board, viewport) * v.zoom;
            [0, 1].map(|i| (cursor[i] - (viewport[i] - board[i] * scale) / 2.0 - v.pan[i]) / scale)
        };
        let mut view = View { zoom: 1.0, pan: [30.0, -10.0] };
        let before = to_board(&view);
        view.zoom_at(2.5, cursor, viewport);
        let after = to_board(&view);
        assert!((0..2).all(|i| (before[i] - after[i]).abs() < 0.01), "{before:?} {after:?}");
        view.zoom_at(1000.0, cursor, viewport);
        assert_eq!(view.zoom, MAX_ZOOM);
    }
}
