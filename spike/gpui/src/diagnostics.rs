//! Frame statistics and the F12 overlay.

use crate::render::{paint_ui_text, ui_rect};
use gpui::{App, Hsla, Window, point, px, rgb};
use std::{collections::VecDeque, time::Instant};

const FRAMES: usize = 120;

#[derive(Default)]
pub struct FrameStats {
    last: Option<Instant>,
    intervals_ms: VecDeque<f32>,
    pub work_ms: f32,
}

impl FrameStats {
    pub fn frame_started(&mut self, now: Instant) {
        if let Some(last) = self.last.replace(now) {
            if self.intervals_ms.len() == FRAMES {
                self.intervals_ms.pop_front();
            }
            self.intervals_ms
                .push_back((now - last).as_secs_f32() * 1000.0);
        }
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

pub struct OverlayInfo<'a> {
    pub sprites: usize,
    pub viewport: (f32, f32),
    pub zoom: f32,
    pub scenario: &'a str,
}

pub fn paint_overlay(stats: &FrameStats, info: &OverlayInfo, window: &mut Window, cx: &mut App) {
    const LINE: f32 = 18.0;
    let frames = &stats.intervals_ms;
    let average = frames.iter().sum::<f32>() / frames.len().max(1) as f32;
    let maximum = frames.iter().copied().fold(0.0, f32::max);
    let fps = if average > 0.0 { 1000.0 / average } else { 0.0 };
    let lines = [
        format!("FPS {fps:.1}"),
        format!(
            "Frame time: last {:.2} ms, average {average:.2} ms, maximum {maximum:.2} ms",
            frames.back().copied().unwrap_or(0.0)
        ),
        format!("Main-thread work: {:.2} ms", stats.work_ms),
        format!("Sprites drawn: {}", info.sprites),
        format!(
            "Physical resolution: {:.0} x {:.0}, zoom {:.2}",
            info.viewport.0, info.viewport.1, info.zoom
        ),
        info.scenario.to_owned(),
    ];
    let origin = point(px(8.0), px(8.0));
    let background = Hsla::from(rgb(0x000000)).opacity(0.8);
    window.paint_layer(|window| {
        let height = LINE * lines.len() as f32 + 12.0;
        ui_rect(origin, 400.0, height, background, window);
        for (i, line) in lines.iter().enumerate() {
            let at = origin + point(px(8.0), px(6.0 + LINE * i as f32));
            paint_ui_text(line, at, 14.0, gpui::white(), window, cx);
        }
    });
}
