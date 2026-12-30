//! Board data: the types of `board.json` and small geometry helpers.

use std::{fs, path::Path};

use serde::{Deserialize, de::DeserializeOwned};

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

#[derive(Deserialize)]
pub struct Element {
    pub id: String,
    pub asset: String,
}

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
pub struct Sprite {
    pub el: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub rot: f32,
    pub flip: bool,
}

#[derive(Clone, Copy, Deserialize, PartialEq, Eq, Hash)]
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

pub fn load_json<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// For each sprite, whether another sprite of the same direction continues it at its left and right end.
/// `eligible` selects the sprites that take part (the track lamp groups).
pub fn abutting_ends(sprites: &[Sprite], eligible: impl Fn(&Sprite) -> bool) -> Vec<[bool; 2]> {
    let direction = |s: &Sprite| {
        let (sin, cos) = s.rot.to_radians().sin_cos();
        [cos, sin]
    };
    let ends = |s: &Sprite| {
        let [cos, sin] = direction(s);
        let (dx, dy) = (cos * s.w / 2.0, sin * s.w / 2.0);
        [[s.x - dx, s.y - dy], [s.x + dx, s.y + dy]]
    };
    let candidates: Vec<usize> = (0..sprites.len()).filter(|&i| eligible(&sprites[i])).collect();
    let mut result = vec![[false; 2]; sprites.len()];
    for &i in &candidates {
        let (a, a_dir) = (ends(&sprites[i]), direction(&sprites[i]));
        for &j in candidates.iter().filter(|&&j| j != i) {
            let (b, b_dir) = (ends(&sprites[j]), direction(&sprites[j]));
            let parallel = (a_dir[0] * b_dir[1] - a_dir[1] * b_dir[0]).abs() < 0.01;
            for side in 0..2 {
                let touches = |p: &[f32; 2]| (p[0] - a[side][0]).hypot(p[1] - a[side][1]) < 0.1;
                result[i][side] |= parallel && b.iter().any(touches);
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(x: f32, y: f32, rot: f32) -> Sprite {
        Sprite { el: "t".into(), x, y, w: 12.0, h: 4.0, rot, flip: false }
    }

    #[test]
    fn finds_neighbours_along_a_track() {
        let row = [group(6.0, 0.0, 0.0), group(18.0, 0.0, 0.0), group(40.0, 0.0, 0.0)];
        assert_eq!(abutting_ends(&row, |_| true), [[false, true], [true, false], [false, false]]);
    }

    #[test]
    fn finds_neighbours_on_a_diagonal() {
        let (sin, cos) = 63.43_f32.to_radians().sin_cos();
        let row = [group(0.0, 0.0, 63.43), group(12.0 * cos, 12.0 * sin, 63.43)];
        assert_eq!(abutting_ends(&row, |_| true), [[false, true], [true, false]]);
    }
}
