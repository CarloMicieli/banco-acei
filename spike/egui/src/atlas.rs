//! Rasterised pictures, packed into one texture per scale, and the cache that decides when to make them.
//!
//! - `Fit::Exact`: made for one scale and one sub-pixel origin. Drawn 1:1 on whole pixels: as sharp as it can be.
//! - `Fit::Level`: made for one step of a fixed ladder of scales, and drawn slightly reduced. Used while the
//!   scale is changing, so that a zoom needs a handful of rasters and not one per frame.

use std::{
    collections::HashMap,
    sync::{Arc, mpsc},
    thread,
    time::{Duration, Instant},
};

use egui::{Color32, ColorImage, Context, TextureHandle, TextureOptions};
use resvg::tiny_skia::Pixmap;

use crate::{assets::Raster, log, scene::Scene};

/// The view must keep its scale this long before it gets an exact atlas.
const SETTLE: Duration = Duration::from_millis(120);
/// Atlases kept, including the one in use.
const CACHE_SIZE: usize = 6;
/// Exact atlases distinguish this many sub-pixel positions per axis, up to `MAX_PHASE_SCALE` pixels per unit.
/// Above that scale a shift of half a pixel is negligible, and the copies would cost much memory.
const PHASES: f32 = 4.0;
const MAX_PHASE_SCALE: f32 = 2.5;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fit {
    /// Scale (pixels per unit), and fractional pixel position of the board's origin.
    Exact(f32, [f32; 2]),
    /// Scale
    Level(f32),
}

impl Fit {
    pub fn scale(self) -> f32 {
        match self {
            Fit::Exact(scale, _) | Fit::Level(scale) => scale,
        }
    }
}

/// Place of a picture in the texture, and its offset from the anchor pixel. In pixels.
#[derive(Clone, Copy)]
pub struct Entry {
    pub offset: [f32; 2],
    pub size: [f32; 2],
    pub uv: egui::Rect,
}

pub struct Atlas {
    pub fit: Fit,
    pub texture: TextureHandle,
    pub entries: Vec<Entry>,
    /// The entry of every slot of the scene.
    pub slot_entries: Vec<u32>,
    /// `Fit::Exact` only: the anchor pixel of every item, relative to the board's origin pixel.
    pub item_pixels: Vec<[f32; 2]>,
}

impl Atlas {
    pub fn build(scene: &Scene, fit: Fit, ctx: &Context, threads: usize) -> Result<Self, String> {
        let start = Instant::now();
        let scale = fit.scale();
        let mut item_pixels = Vec::new();
        let mut keys: Vec<(usize, [f32; 2])> = Vec::new();
        let mut known = HashMap::new();
        let mut slot_entries = Vec::with_capacity(scene.slots.len());
        for (i, item) in scene.items.iter().enumerate() {
            let mut phase = [0.0; 2];
            if let Fit::Exact(_, origin) = fit {
                let phases = if scale <= MAX_PHASE_SCALE { PHASES } else { 1.0 };
                let snapped = [origin[0] + item.x * scale, origin[1] + item.y * scale]
                    .map(|v| (v * phases).round() / phases);
                item_pixels.push(snapped.map(f32::floor));
                phase = snapped.map(|v| v - v.floor());
            }
            let end = scene.items.get(i + 1).map_or(scene.slots.len(), |next| next.first_slot);
            for &stamp in &scene.slots[item.first_slot..end] {
                let entry = *known.entry((stamp, phase.map(f32::to_bits))).or_insert_with(|| {
                    keys.push((stamp, phase));
                    keys.len() as u32 - 1
                });
                slot_entries.push(entry);
            }
        }

        let rasters = rasterise(scene, scale, &keys, threads);
        let max_side = ctx.input(|i| i.max_texture_side);
        let (positions, [w, h]) = pack(&rasters, max_side)
            .ok_or_else(|| format!("atlas for {fit:?} exceeds the {max_side} pixel texture limit"))?;

        let mut pixels = vec![Color32::TRANSPARENT; w * h];
        let mut entries = Vec::with_capacity(rasters.len());
        for (raster, [x, y]) in rasters.iter().zip(positions) {
            let (pw, ph) = (raster.pixmap.width() as usize, raster.pixmap.height() as usize);
            copy(&raster.pixmap, &mut pixels[y * w + x..], w);
            let uv = |x: usize, y: usize| egui::pos2(x as f32 / w as f32, y as f32 / h as f32);
            entries.push(Entry {
                offset: [raster.x, raster.y],
                size: [pw as f32, ph as f32],
                uv: egui::Rect::from_min_max(uv(x, y), uv(x + pw, y + ph)),
            });
        }
        let texture = ctx.load_texture("board", ColorImage::new([w, h], pixels), TextureOptions::LINEAR);
        let build_ms = start.elapsed().as_secs_f32() * 1000.0;
        log(format_args!("atlas {fit:?}: {} pictures, {w}x{h}, {build_ms:.1} ms", entries.len()));
        Ok(Self { fit, texture, entries, slot_entries, item_pixels })
    }
}

fn rasterise(scene: &Scene, scale: f32, keys: &[(usize, [f32; 2])], threads: usize) -> Vec<Raster> {
    let one =
        |&(stamp, phase): &(usize, [f32; 2])| scene.assets.rasterise(&scene.stamps[stamp], scale, phase);
    let chunk = keys.len().div_ceil(threads).max(1);
    thread::scope(|scope| {
        let workers: Vec<_> = keys
            .chunks(chunk)
            .map(|part| scope.spawn(move || part.iter().map(one).collect::<Vec<_>>()))
            .collect();
        workers.into_iter().flat_map(|w| w.join().expect("rasteriser thread")).collect()
    })
}

/// Shelf packing, tallest first. Returns the positions and the texture size.
fn pack(rasters: &[Raster], max_side: usize) -> Option<(Vec<[usize; 2]>, [usize; 2])> {
    let size = |i: usize| (rasters[i].pixmap.width() as usize, rasters[i].pixmap.height() as usize);
    let area: usize = (0..rasters.len()).map(|i| size(i).0 * size(i).1).sum();
    let widest = (0..rasters.len()).map(|i| size(i).0).max()?;
    let width = ((area as f64).sqrt() as usize).max(widest).next_multiple_of(64).min(max_side);
    let mut order: Vec<usize> = (0..rasters.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(size(i).1));
    let mut positions = vec![[0; 2]; rasters.len()];
    let (mut x, mut y, mut shelf) = (0, 0, 0);
    for i in order {
        let (w, h) = size(i);
        if x + w > width {
            (x, y, shelf) = (0, y + shelf, 0);
        }
        positions[i] = [x, y];
        x += w;
        shelf = shelf.max(h);
    }
    let height = y + shelf;
    (widest <= width && height <= max_side).then_some((positions, [width, height]))
}

/// Copy a picture into the atlas. Both sides are premultiplied RGBA.
fn copy(pixmap: &Pixmap, target: &mut [Color32], stride: usize) {
    for (row, source) in pixmap.pixels().chunks_exact(pixmap.width() as usize).enumerate() {
        for (to, p) in target[row * stride..].iter_mut().zip(source) {
            *to = Color32::from_rgba_premultiplied(p.red(), p.green(), p.blue(), p.alpha());
        }
    }
}

pub struct AtlasCache {
    scene: Arc<Scene>,
    /// Most recently used last.
    atlases: Vec<Atlas>,
    /// The atlas being made by the background thread.
    pending: Option<Fit>,
    failed: Vec<Fit>,
    sender: mpsc::Sender<(Fit, Result<Atlas, String>)>,
    receiver: mpsc::Receiver<(Fit, Result<Atlas, String>)>,
    /// The last exact fit asked for, and since when.
    wanted: Option<(Fit, Instant)>,
}

impl AtlasCache {
    pub fn new(scene: Arc<Scene>) -> Self {
        let (sender, receiver) = mpsc::channel();
        Self { scene, atlases: vec![], pending: None, failed: vec![], sender, receiver, wanted: None }
    }

    /// The best atlas available now for the wanted (exact) fit. Better ones are made in the background and
    /// a repaint is requested when they are ready. Only the very first atlas blocks.
    pub fn get(&mut self, wanted: Fit, ctx: &Context) -> Result<&Atlas, String> {
        while let Ok((fit, result)) = self.receiver.try_recv() {
            self.pending = None;
            match result {
                Ok(atlas) => self.atlases.insert(0, atlas),
                Err(message) => {
                    eprintln!("{message}");
                    self.failed.push(fit);
                }
            }
        }
        let now = Instant::now();
        let since = match self.wanted {
            Some((fit, since)) if fit == wanted => since,
            _ => now,
        };
        self.wanted = Some((wanted, since));

        if self.atlases.is_empty() {
            self.atlases.push(Atlas::build(&self.scene, wanted, ctx, 8)?);
        }
        if let Some(i) = self.position(wanted) {
            return Ok(self.touch(i));
        }

        let level = Fit::Level(level_above(wanted.scale()));
        if since != now && now - since >= SETTLE {
            self.request(wanted, ctx);
        } else {
            if self.position(level).is_none() {
                self.request(level, ctx);
            }
            ctx.request_repaint_after(SETTLE);
        }
        let i = self.position(level).unwrap_or_else(|| self.nearest(wanted.scale()));
        Ok(self.touch(i))
    }

    fn position(&self, fit: Fit) -> Option<usize> {
        self.atlases.iter().position(|a| a.fit == fit)
    }

    /// The smallest atlas that is not too small, else the largest one.
    fn nearest(&self, scale: f32) -> usize {
        let rank = |a: &Atlas| {
            let s = a.fit.scale();
            if s >= scale { s / scale } else { 1000.0 * scale / s }
        };
        let best = (0..self.atlases.len())
            .min_by(|&a, &b| rank(&self.atlases[a]).total_cmp(&rank(&self.atlases[b])));
        best.expect("there is always an atlas")
    }

    fn touch(&mut self, i: usize) -> &Atlas {
        let atlas = self.atlases.remove(i);
        self.atlases.push(atlas);
        if self.atlases.len() > CACHE_SIZE {
            self.atlases.remove(0);
        }
        self.atlases.last().expect("just pushed")
    }

    fn request(&mut self, fit: Fit, ctx: &Context) {
        if self.pending.is_some() || self.failed.contains(&fit) {
            return; // When the pending one arrives, it causes a repaint and the request is made again.
        }
        self.pending = Some(fit);
        let (scene, sender, ctx) = (self.scene.clone(), self.sender.clone(), ctx.clone());
        thread::spawn(move || {
            let _ = sender.send((fit, Atlas::build(&scene, fit, &ctx, 4)));
            ctx.request_repaint();
        });
    }
}

/// The step at or above `scale` on a ladder of factors of the square root of two.
fn level_above(scale: f32) -> f32 {
    2f32.powf((scale.log2() * 2.0 - 0.001).ceil() / 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_reduce_by_at_most_root_two() {
        for i in 1..200 {
            let scale = i as f32 * 0.05;
            let ratio = level_above(scale) / scale;
            assert!((0.999..1.415).contains(&ratio), "{scale}: {ratio}");
        }
    }
}
