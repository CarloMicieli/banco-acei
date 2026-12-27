//! Offscreen screenshots: the same view, painter and GPU renderer as in the window, drawn into a texture.

use crate::{Panel, render::REFINE_INTERVAL};
use gpui::{HeadlessAppContext, prelude::*, px, size};
use std::{path::Path, sync::Arc, time::Instant};

/// Scale factor of the display the spike is measured on.
const DEVICE_SCALE: f32 = 1.25;

pub fn save(file: &Path, physical: (f32, f32), scenario: usize) -> Result<(), String> {
    let mut cx = HeadlessAppContext::with_platform(
        gpui_platform::current_platform(true).text_system(),
        Arc::new(()),
        gpui_platform::current_headless_renderer,
    );
    let logical = size(px(physical.0 / DEVICE_SCALE), px(physical.1 / DEVICE_SCALE));
    let window = cx
        .open_window(logical, |window, cx| {
            cx.new(|cx| {
                Panel::new(scenario, Instant::now(), window, cx).unwrap_or_else(|e| crate::fail(e))
            })
        })
        .map_err(|e| e.to_string())?;
    cx.simulate_window_scale_factor_change(window.into(), DEVICE_SCALE);
    // The window opened at another scale: let the bitmaps be renewed for this one.
    std::thread::sleep(REFINE_INTERVAL);
    cx.update_window(window.into(), |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    })
    .map_err(|e| e.to_string())?;
    let image = cx
        .capture_screenshot(window.into())
        .map_err(|e| e.to_string())?;
    if (image.width() as f32, image.height() as f32) != physical {
        return Err(format!("got {}x{}", image.width(), image.height()));
    }
    image.save(file).map_err(|e| e.to_string())
}
