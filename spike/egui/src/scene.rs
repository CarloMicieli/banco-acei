//! The drawable form of the board: one item per sprite and label, each pointing at the pictures it can show.

use std::collections::{HashMap, hash_map::Entry};

use crate::{
    assets::{AssetId, Assets, Stamp},
    board::{Anchor, Board, abutting_ends},
    scenarios::{Change, Scenarios},
};

/// A sprite or a label. Its pictures are the slots `first_slot..next item's first_slot`.
pub struct Item {
    pub x: f32,
    pub y: f32,
    pub first_slot: usize,
}

/// Everything that never changes after loading. Shared with the rasteriser thread.
pub struct Scene {
    pub assets: Assets,
    /// Distinct pictures (asset, size, rotation, flip, neighbours).
    pub stamps: Vec<Stamp>,
    /// Sprites, then labels: the paint order.
    pub items: Vec<Item>,
    /// The stamp of every slot.
    pub slots: Vec<usize>,
    /// The asset of every slot; labels have none.
    slot_assets: Vec<Option<AssetId>>,
    /// The sprites of every element.
    element_sprites: Vec<Vec<usize>>,
}

impl Scene {
    pub fn new(mut assets: Assets, board: &Board, scenarios: &Scenarios) -> Result<Self, String> {
        let element_index: HashMap<&str, usize> =
            board.elements.iter().enumerate().map(|(i, e)| (e.id.as_str(), i)).collect();
        let elements = board.sprites.iter().map(|s| {
            element_index
                .get(s.el.as_str())
                .copied()
                .ok_or_else(|| format!("sprite of unknown element {}", s.el))
        });
        let elements = elements.collect::<Result<Vec<usize>, _>>()?;

        let (mut stamps, mut items, mut slots, mut slot_assets) = (vec![], vec![], vec![], vec![]);
        let mut element_sprites = vec![vec![]; board.elements.len()];

        let bleeds = abutting_ends(&board.sprites, |s| {
            board.elements[element_index[s.el.as_str()]].asset.starts_with("cdb-")
        });
        let mut known = HashMap::new();
        for ((sprite, &element), bleed) in board.sprites.iter().zip(&elements).zip(bleeds) {
            element_sprites[element].push(items.len());
            items.push(Item { x: sprite.x, y: sprite.y, first_slot: slots.len() });
            let mut options: Vec<AssetId> = scenarios.assets.iter().map(|s| s[element]).collect();
            options.sort_unstable();
            options.dedup();
            for asset in options {
                let key = (asset, [sprite.w, sprite.h, sprite.rot].map(f32::to_bits), sprite.flip, bleed);
                slots.push(*known.entry(key).or_insert_with(|| {
                    stamps.push(assets.sprite_stamp(asset, sprite, bleed));
                    stamps.len() - 1
                }));
                slot_assets.push(Some(asset));
            }
        }

        let mut outlines: HashMap<(&str, bool, Anchor), usize> = HashMap::new();
        let mut known = HashMap::new();
        // The data has an empty label: nothing to draw.
        for text in board.texts.iter().filter(|t| !t.text.trim().is_empty()) {
            let key = (text.text.as_str(), text.bold, text.anchor);
            let tree = match outlines.get(&key) {
                Some(&tree) => tree,
                None => {
                    let tree = assets.add_text(&text.text, text.bold, text.anchor)?;
                    outlines.insert(key, tree);
                    tree
                }
            };
            let key = (tree, text.size.to_bits());
            let stamp = match known.entry(key) {
                Entry::Occupied(entry) => *entry.get(),
                Entry::Vacant(entry) => {
                    let stamp = assets.text_stamp(tree, text.size);
                    stamps.push(stamp.ok_or_else(|| format!("{:?} has no glyphs", text.text))?);
                    *entry.insert(stamps.len() - 1)
                }
            };
            items.push(Item { x: text.x, y: text.y, first_slot: slots.len() });
            slots.push(stamp);
            slot_assets.push(None);
        }
        Ok(Self { assets, stamps, items, slots, slot_assets, element_sprites })
    }

    pub fn is_label(&self, item: usize) -> bool {
        self.slot_assets[self.items[item].first_slot].is_none()
    }

    /// The slot each item shows in a scenario.
    pub fn initial_slots(&self, element_assets: &[AssetId]) -> Vec<usize> {
        let mut current: Vec<usize> = self.items.iter().map(|i| i.first_slot).collect();
        for (element, &asset) in element_assets.iter().enumerate() {
            self.apply(&mut current, &[Change { element, asset }]);
        }
        current
    }

    /// Point the sprites of the changed elements at their new picture. Nothing else is touched.
    pub fn apply(&self, current: &mut [usize], changes: &[Change]) {
        for change in changes {
            for &item in &self.element_sprites[change.element] {
                let mut slot = self.items[item].first_slot;
                while self.slot_assets[slot] != Some(change.asset) {
                    slot += 1;
                }
                current[item] = slot;
            }
        }
    }
}
