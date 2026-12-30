//! Board data and geometry. Everything is in board units until `View` maps it to physical pixels.

use serde::Deserialize;
use std::{collections::HashMap, path::Path};

#[derive(Deserialize)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub color: String,
}

#[derive(Deserialize)]
pub struct Line {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    pub width: f32,
    pub color: String,
}

#[derive(Deserialize)]
pub struct Element {
    pub id: String,
    pub asset: String,
}

#[derive(Deserialize)]
pub struct Sprite {
    pub el: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub rot: f32,
    pub flip: bool,
}

#[derive(Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Anchor {
    Start,
    Middle,
    End,
}

#[derive(Deserialize)]
pub struct Text {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub bold: bool,
    pub anchor: Anchor,
}

#[derive(Deserialize)]
pub struct Board {
    pub width: f32,
    pub height: f32,
    pub background: String,
    pub elements: Vec<Element>,
    pub rects: Vec<Rect>,
    pub lines: Vec<Line>,
    pub sprites: Vec<Sprite>,
    pub texts: Vec<Text>,
}

impl Board {
    pub fn load(shared: &Path) -> Result<Self, String> {
        let path = shared.join("board.json");
        let json =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        serde_json::from_str(&json).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// Element id to its position in `elements`.
    pub fn element_index(&self) -> HashMap<&str, usize> {
        let ids = self.elements.iter().enumerate();
        ids.map(|(i, e)| (e.id.as_str(), i)).collect()
    }
}

/// `#rrggbb` as a number.
pub fn parse_color(hex: &str) -> Result<u32, String> {
    hex.strip_prefix('#')
        .filter(|h| h.len() == 6)
        .and_then(|h| u32::from_str_radix(h, 16).ok())
        .ok_or_else(|| format!("bad colour {hex}"))
}

/// The user's view: fit to the window, then zoom and pan. All lengths are physical pixels.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct View {
    pub zoom: f32,
    pub pan: (f32, f32),
}

impl Default for View {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            pan: (0.0, 0.0),
        }
    }
}

/// Board to physical pixels: `pixel = origin + scale * board`.
///
/// The origin is a whole number of pixels, so panning never changes where an
/// edge falls inside a pixel, and cached bitmaps can be copied one to one.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Transform {
    pub scale: f32,
    pub origin: (f32, f32),
}

pub const MIN_ZOOM: f32 = 0.25;
pub const MAX_ZOOM: f32 = 12.0;

pub fn fit_scale(board: (f32, f32), viewport: (f32, f32)) -> f32 {
    (viewport.0 / board.0).min(viewport.1 / board.1)
}

impl View {
    pub fn transform(&self, board: (f32, f32), viewport: (f32, f32)) -> Transform {
        let scale = fit_scale(board, viewport) * self.zoom;
        let origin = |v: f32, b: f32, pan: f32| ((v - b * scale) / 2.0 + pan).round();
        Transform {
            scale,
            origin: (
                origin(viewport.0, board.0, self.pan.0),
                origin(viewport.1, board.1, self.pan.1),
            ),
        }
    }

    /// Zoom by `factor`, keeping the board point under `cursor` in place.
    pub fn zoom_at(&mut self, factor: f32, cursor: (f32, f32), viewport: (f32, f32)) {
        let zoom = (self.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
        let ratio = zoom / self.zoom;
        let from_centre = (cursor.0 - viewport.0 / 2.0, cursor.1 - viewport.1 / 2.0);
        self.pan.0 = from_centre.0 - (from_centre.0 - self.pan.0) * ratio;
        self.pan.1 = from_centre.1 - (from_centre.1 - self.pan.1) * ratio;
        self.zoom = zoom;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_board_loads_and_references_resolve() {
        let board = Board::load(&crate::shared_dir()).unwrap();
        assert_eq!((board.width, board.height), (2664.0, 1194.0));
        let index = board.element_index();
        assert_eq!(index.len(), board.elements.len(), "duplicate element ids");
        assert!(
            board
                .sprites
                .iter()
                .all(|s| index.contains_key(s.el.as_str()))
        );
    }

    #[test]
    fn colours() {
        assert_eq!(parse_color("#c0c0c0"), Ok(0xc0c0c0));
        assert!(parse_color("red").is_err());
    }

    #[test]
    fn board_is_fitted_and_centred() {
        let t = View::default().transform((2664.0, 1194.0), (1920.0, 1080.0));
        assert!((t.scale - 1920.0 / 2664.0).abs() < 1e-6);
        assert_eq!(t.origin, (0.0, 110.0));
    }

    #[test]
    fn zoom_keeps_the_point_under_the_cursor() {
        let (board, viewport, cursor) = ((2664.0, 1194.0), (1920.0, 1080.0), (300.0, 700.0));
        let mut view = View::default();
        let at = |t: Transform| (cursor.1 - t.origin.1) / t.scale;
        let before = at(view.transform(board, viewport));
        view.zoom_at(2.5, cursor, viewport);
        assert!((at(view.transform(board, viewport)) - before).abs() < 1.0);
    }
}
