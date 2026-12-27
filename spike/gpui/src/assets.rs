//! SVG assets: parsed once, then rasterised for an exact size, rotation and position inside the pixel.

use gpui::RenderImage;
use image::{Frame, RgbaImage};
use resvg::{
    tiny_skia::{FillRule, Mask, PathBuilder, Pixmap, Rect, Transform},
    usvg::{Options, Tree},
};
use smallvec::smallvec;
use std::{path::Path, sync::Arc};

pub struct Assets {
    /// In the order of `Scenarios::assets`.
    trees: Vec<Tree>,
}

/// How to rasterise one asset. Lengths are physical pixels.
#[derive(Clone, Copy)]
pub struct RasterSpec {
    pub asset: u16,
    pub size: (f32, f32),
    /// Degrees, clockwise.
    pub rot: f32,
    pub flip: bool,
    /// Position of the sprite's centre inside its pixel, 0 to 1.
    pub phase: (f32, f32),
}

pub struct Raster {
    /// BGRA with straight alpha, as GPUI wants it.
    pixels: Vec<u8>,
    /// Top-left pixel of the bitmap relative to the pixel that holds the sprite's centre.
    pub offset: (i32, i32),
    pub size: (u32, u32),
}

/// Where a bitmap ended up: position in one of the sheets made by `pack`.
pub struct Cell {
    pub sheet: usize,
    pub position: (u32, u32),
}

/// Copies bitmaps into as few images as possible. GPUI uploads every image on
/// its own, and hundreds of small uploads in one frame take tens of milliseconds.
pub fn pack(rasters: &[Raster]) -> (Vec<Arc<RenderImage>>, Vec<Cell>) {
    const SIDE: u32 = 2048;
    /// Transparent space around each bitmap, for the linear filter when it is stretched.
    const GAP: u32 = 1;

    let mut sheets: Vec<(u32, u32)> = Vec::new();
    let mut cells = Vec::with_capacity(rasters.len());
    let (mut x, mut y, mut row) = (0, 0, 0);
    for raster in rasters {
        let (w, h) = (raster.size.0 + 2 * GAP, raster.size.1 + 2 * GAP);
        if x > 0 && x + w > SIDE {
            (x, y, row) = (0, y + row, 0);
        }
        if sheets.is_empty() || (y > 0 && y + h > SIDE) {
            sheets.push((0, 0));
            (x, y, row) = (0, 0, 0);
        }
        cells.push(Cell {
            sheet: sheets.len() - 1,
            position: (x + GAP, y + GAP),
        });
        x += w;
        row = row.max(h);
        if let Some(size) = sheets.last_mut() {
            *size = (size.0.max(x), size.1.max(y + h));
        }
    }

    let mut images: Vec<_> = sheets.iter().map(|s| RgbaImage::new(s.0, s.1)).collect();
    for (raster, cell) in rasters.iter().zip(&cells) {
        let image = &mut images[cell.sheet];
        let stride = image.width() as usize * 4;
        let row_bytes = raster.size.0 as usize * 4;
        let start = cell.position.1 as usize * stride + cell.position.0 as usize * 4;
        let target: &mut [u8] = image;
        for (line, source) in raster.pixels.chunks_exact(row_bytes).enumerate() {
            let at = start + line * stride;
            target[at..at + row_bytes].copy_from_slice(source);
        }
    }
    let to_image = |image| Arc::new(RenderImage::new(smallvec![Frame::new(image)]));
    (images.into_iter().map(to_image).collect(), cells)
}

impl Assets {
    pub fn load(shared: &Path, names: &[String]) -> Result<Self, String> {
        let load = |name: &String| {
            let path = shared.join("assets").join(format!("{name}.svg"));
            let data = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            Tree::from_data(&data, &Options::default())
                .map_err(|e| format!("{}: {e}", path.display()))
        };
        let trees = names.iter().map(load).collect::<Result<_, _>>()?;
        Ok(Self { trees })
    }

    pub fn rasterise(&self, spec: &RasterSpec) -> Raster {
        let tree = &self.trees[spec.asset as usize];
        let (w, h) = spec.size;
        let sprite = Transform::from_translate(spec.phase.0, spec.phase.1)
            .pre_rotate(spec.rot)
            .pre_scale(if spec.flip { -1.0 } else { 1.0 }, 1.0);

        let bounds = Rect::from_xywh(-w / 2.0, -h / 2.0, w, h).expect("sprite size is positive");
        let outline = PathBuilder::from_rect(bounds);
        let covered = outline
            .clone()
            .transform(sprite)
            .expect("finite transform")
            .bounds();
        // The epsilon keeps rounding noise from adding an empty row or column.
        let left = (covered.left() + 1e-3).floor();
        let top = (covered.top() + 1e-3).floor();
        let width = ((covered.right() - 1e-3).ceil() - left).max(1.0) as u32;
        let height = ((covered.bottom() - 1e-3).ceil() - top).max(1.0) as u32;

        let mut pixmap = Pixmap::new(width, height).expect("sprite bitmap size");
        let sprite = sprite.post_translate(-left, -top);
        // As a browser does for a viewBox: uniform scale, centred, clipped to the box.
        let fit = (w / tree.size().width()).min(h / tree.size().height());
        let art = sprite
            .pre_scale(fit, fit)
            .pre_translate(-tree.size().width() / 2.0, -tree.size().height() / 2.0);
        resvg::render(tree, art, &mut pixmap.as_mut());
        let mut clip = Mask::new(width, height).expect("sprite bitmap size");
        clip.fill_path(&outline, FillRule::Winding, true, sprite);
        pixmap.apply_mask(&clip);

        let mut pixels = Vec::with_capacity(pixmap.data().len());
        for pixel in pixmap.pixels() {
            let c = pixel.demultiply();
            pixels.extend_from_slice(&[c.blue(), c.green(), c.red(), c.alpha()]);
        }
        Raster {
            pixels,
            offset: (left as i32, top as i32),
            size: (width, height),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_bitmaps_do_not_overlap() {
        let raster = |i: u32| Raster {
            pixels: vec![255; (4 * (300 + i) * 200) as usize],
            offset: (0, 0),
            size: (300 + i, 200),
        };
        let rasters: Vec<_> = (0..100).map(raster).collect();
        let (sheets, cells) = pack(&rasters);
        assert!(sheets.len() > 1);
        let opaque: usize = sheets
            .iter()
            .map(|s| {
                s.as_bytes(0)
                    .unwrap()
                    .chunks(4)
                    .filter(|p| p[3] == 255)
                    .count()
            })
            .sum();
        let expected: u32 = rasters.iter().map(|r| r.size.0 * r.size.1).sum();
        assert_eq!(opaque as u32, expected);
        assert_eq!(cells.len(), rasters.len());
    }

    #[test]
    fn flip_and_rotation_move_the_red_lamp() {
        let names = ["segnale-2-luci-rosso".to_string()];
        let assets = Assets::load(&crate::shared_dir(), &names).unwrap();
        let spec = |rot, flip| RasterSpec {
            asset: 0,
            size: (102.0, 24.0),
            rot,
            flip,
            phase: (0.0, 0.0),
        };
        // The red lamp is at x = 102 in a viewBox from 12 to 114: 39 right of the centre.
        let is_red = |r: &Raster, dx: i32, dy: i32| {
            let (x, y) = ((dx - r.offset.0) as u32, (dy - r.offset.1) as u32);
            let i = ((y * r.size.0 + x) * 4) as usize;
            r.pixels[i..i + 4] == [0x1c, 0x2b, 0xff, 0xff]
        };
        assert!(is_red(&assets.rasterise(&spec(0.0, false)), 39, 0));
        assert!(is_red(&assets.rasterise(&spec(0.0, true)), -39, 0));
        assert!(is_red(&assets.rasterise(&spec(90.0, false)), 0, 39));
    }
}
