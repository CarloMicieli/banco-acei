//! Frame statistics and the F12 overlay.

use std::time::Instant;

use egui::{Align2, Color32, FontId, Painter, pos2, vec2};

const WINDOW: usize = 120;

#[derive(Default)]
pub struct FrameStats {
    last_start: Option<Instant>,
    /// Ring of the last intervals between frame starts, in milliseconds.
    intervals: Vec<f32>,
    next: usize,
}

impl FrameStats {
    /// Record a frame start.
    pub fn frame(&mut self, now: Instant) {
        if let Some(last) = self.last_start.replace(now) {
            let ms = (now - last).as_secs_f32() * 1000.0;
            if self.intervals.len() < WINDOW {
                self.intervals.push(ms);
            } else {
                self.intervals[self.next] = ms;
            }
            self.next = (self.next + 1) % WINDOW;
        }
    }

    /// Start again, so that the pause before the overlay was opened does not count.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Last, average and maximum interval.
    fn summary(&self) -> Option<[f32; 3]> {
        let last = *self.intervals.get((self.next + WINDOW - 1) % WINDOW)?;
        let sum: f32 = self.intervals.iter().sum();
        Some([last, sum / self.intervals.len() as f32, self.intervals.iter().copied().fold(0.0, f32::max)])
    }
}

pub struct Overlay<'a> {
    pub work_ms: f32,
    pub sprites: usize,
    pub labels: usize,
    pub viewport: [f32; 2],
    pub zoom: f32,
    pub scenario: &'a str,
}

pub fn paint_overlay(painter: &Painter, stats: &FrameStats, o: &Overlay) {
    let [last, average, max] = stats.summary().unwrap_or_default();
    let fps = if average > 0.0 { 1000.0 / average } else { 0.0 };
    let text = format!(
        "FPS {fps:.1}\nFrame {last:.2} ms, average {average:.2}, maximum {max:.2}\nWork {:.2} ms\n\
         Sprites {}, labels {}\n{} x {} pixels, zoom {:.2}\n{}",
        o.work_ms, o.sprites, o.labels, o.viewport[0], o.viewport[1], o.zoom, o.scenario
    );
    let galley = painter.layout_no_wrap(text, FontId::proportional(14.0), Color32::WHITE);
    let rect = Align2::LEFT_TOP.anchor_size(pos2(8.0, 8.0), galley.size() + vec2(16.0, 12.0));
    painter.rect_filled(rect, 0.0, Color32::from_black_alpha(210));
    painter.galley(rect.min + vec2(8.0, 6.0), galley, Color32::WHITE);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn summary_covers_the_last_frames() {
        let mut stats = FrameStats::default();
        let mut now = Instant::now();
        stats.frame(now);
        assert_eq!(stats.summary(), None);
        for ms in std::iter::once(500).chain(std::iter::repeat_n(10, WINDOW - 1)).chain([20]) {
            now += Duration::from_millis(ms);
            stats.frame(now);
        }
        let [last, average, max] = stats.summary().unwrap();
        assert!((last - 20.0).abs() < 0.01 && (max - 20.0).abs() < 0.01 && (average - 10.083).abs() < 0.01);
    }
}
