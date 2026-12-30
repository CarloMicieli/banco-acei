//! SVG assets: every file is parsed once; labels are turned into outlines once, with the shared fonts.
//! `Stamp`s are the distinct pictures the board needs, and can be rasterised at any scale.

use std::{fs, path::Path};

use resvg::{
    tiny_skia::{FillRule, Mask, PathBuilder, Pixmap, Rect, Transform},
    usvg::{FontdbResolver, Options, Resolvers, Tree, fontdb::Database},
};

use crate::board::{Anchor, Sprite};

pub type AssetId = usize;

/// Labels are parsed at this font size and scaled as outlines.
const TEXT_EM: f32 = 100.0;

/// Transparent pixels around each raster, so that linear filtering never reaches a neighbour in the atlas.
const MARGIN: f32 = 1.0;

/// How far a lamp group may extend over the next one, in board units: the strip in the SVG
/// continues 3 units (1 board unit) past its view box, and the first lamp is further away.
const MAX_BLEED: f32 = 1.0;

pub struct Assets {
    names: Vec<String>,
    trees: Vec<Tree>,
    fonts: FontdbResolver,
}

/// One picture: a tree with its placement relative to an anchor point, in board units.
pub struct Stamp {
    tree: usize,
    /// From tree coordinates to board units.
    transform: Transform,
    /// Visible area in tree coordinates.
    area: Rect,
    /// Sides (left, right) where the picture runs on under an adjacent one.
    bleed: [bool; 2],
    clip: bool,
}

/// Rasterised stamp. `x, y`: top-left corner relative to the pixel that holds the anchor point.
pub struct Raster {
    pub x: f32,
    pub y: f32,
    pub pixmap: Pixmap,
}

impl Assets {
    pub fn load(shared: &Path) -> Result<Self, String> {
        let fonts_dir = shared.join("fonts");
        let mut db = Database::new();
        for file in ["FiraSansCondensed-Bold.otf", "FiraSansCondensed-Medium.otf"] {
            db.load_font_data(fs::read(fonts_dir.join(file)).map_err(|e| format!("{file}: {e}"))?);
        }
        let mut assets = Self { names: vec![], trees: vec![], fonts: FontdbResolver::new(move || db) };

        let dir = shared.join("assets");
        let entries = fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
        paths.retain(|p| p.extension().is_some_and(|e| e == "svg"));
        paths.sort_by(|a, b| a.file_stem().cmp(&b.file_stem()));
        for path in paths {
            let svg = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            assets.parse(&svg)?;
            assets.names.push(path.file_stem().unwrap_or_default().to_string_lossy().into_owned());
        }
        Ok(assets)
    }

    fn parse(&mut self, svg: &str) -> Result<usize, String> {
        let resolvers = Resolvers { font: &self.fonts, ..Default::default() };
        let tree = Tree::from_str(svg, &Options::default(), &resolvers).map_err(|e| e.to_string())?;
        self.trees.push(tree);
        Ok(self.trees.len() - 1)
    }

    pub fn id(&self, name: &str) -> Result<AssetId, String> {
        self.names.binary_search_by(|n| n.as_str().cmp(name)).map_err(|_| format!("unknown asset {name}"))
    }

    /// Outlines of a label. The result is a tree index for `text_stamp`.
    pub fn add_text(&mut self, text: &str, bold: bool, anchor: Anchor) -> Result<usize, String> {
        let weight = if bold { 700 } else { 500 };
        let anchor = match anchor {
            Anchor::Start => "start",
            Anchor::Middle => "middle",
            Anchor::End => "end",
        };
        let text = text.replace('&', "&amp;").replace('<', "&lt;");
        self.parse(&format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1"><text font-family="Fira Sans Condensed" font-weight="{weight}" font-size="{TEXT_EM}" text-anchor="{anchor}">{text}</text></svg>"#
        ))
    }

    /// `None` for a label without any ink.
    pub fn text_stamp(&self, tree: usize, size: f32) -> Option<Stamp> {
        let scale = size / TEXT_EM;
        let area = self.trees[tree].root().abs_stroke_bounding_box()?;
        Some(Stamp {
            tree,
            transform: Transform::from_scale(scale, scale),
            area,
            bleed: [false; 2],
            clip: false,
        })
    }

    pub fn sprite_stamp(&self, asset: AssetId, s: &Sprite, bleed: [bool; 2]) -> Stamp {
        let size = self.trees[asset].size();
        let scale = (s.w / size.width()).min(s.h / size.height());
        let transform = Transform::from_rotate(s.rot)
            .pre_scale(if s.flip { -scale } else { scale }, scale)
            .pre_translate(-size.width() / 2.0, -size.height() / 2.0);
        let area = Rect::from_xywh(0.0, 0.0, size.width(), size.height()).expect("SVG sizes are positive");
        Stamp { tree: asset, transform, area, bleed, clip: true }
    }

    /// Draw a stamp at `scale` pixels per board unit, its anchor point `phase` pixels into a pixel.
    pub fn rasterise(&self, stamp: &Stamp, scale: f32, phase: [f32; 2]) -> Raster {
        let to_px =
            Transform::from_translate(phase[0], phase[1]).pre_scale(scale, scale).pre_concat(stamp.transform);
        let area = stamp.visible_area(scale);
        let bounds = area.transform(to_px).expect("finite transform");
        let (x, y) = (bounds.left().floor() - MARGIN, bounds.top().floor() - MARGIN);
        let w = (bounds.right().ceil() + MARGIN - x) as u32;
        let h = (bounds.bottom().ceil() + MARGIN - y) as u32;
        let mut pixmap = Pixmap::new(w, h).expect("a stamp has a positive size");
        let transform = to_px.post_translate(-x, -y);
        resvg::render(&self.trees[stamp.tree], transform, &mut pixmap.as_mut());
        if stamp.clip {
            let mut mask = Mask::new(w, h).expect("same size as the pixmap");
            mask.fill_path(&PathBuilder::from_rect(area), FillRule::Winding, true, transform);
            pixmap.apply_mask(&mask);
        }
        Raster { x, y, pixmap }
    }
}

impl Stamp {
    /// The clip area, extended by one pixel (at most `MAX_BLEED`) where another lamp group follows.
    /// Two antialiased edges that meet inside a pixel would let the background through.
    fn visible_area(&self, scale: f32) -> Rect {
        let units = self.transform.get_scale().0;
        let bleed = (1.0 / scale).min(MAX_BLEED) / units;
        let side = |on: bool| if on { bleed } else { 0.0 };
        let a = self.area;
        Rect::from_ltrb(a.left() - side(self.bleed[0]), a.top(), a.right() + side(self.bleed[1]), a.bottom())
            .expect("extending keeps the order")
    }
}
