//! Keyboard and mouse, translated into application commands.

use gpui::{Keystroke, ScrollDelta};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    Scenario(usize),
    ToggleOverlay,
    ResetView,
}

pub fn command_for(key: &Keystroke) -> Option<Command> {
    if key.modifiers.modified() {
        return None;
    }
    match key.key.as_str() {
        "f2" => Some(Command::Scenario(0)),
        "f3" => Some(Command::Scenario(1)),
        "f4" => Some(Command::Scenario(2)),
        "f5" => Some(Command::ResetView),
        "f12" => Some(Command::ToggleOverlay),
        _ => None,
    }
}

/// Zoom factor of a wheel movement: one notch is 15 %.
pub fn wheel_zoom(delta: &ScrollDelta) -> f32 {
    /// Pixels a touchpad moves for the same effect as one line of a wheel.
    const PIXELS_PER_LINE: f32 = 20.0;
    /// Lines GPUI reports for one notch.
    const LINES_PER_NOTCH: f32 = 3.0;
    let lines = match delta {
        ScrollDelta::Lines(lines) => lines.y,
        ScrollDelta::Pixels(pixels) => f32::from(pixels.y) / PIXELS_PER_LINE,
    };
    1.15f32.powf(lines / LINES_PER_NOTCH)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn function_keys() {
        let command = |key| command_for(&Keystroke::parse(key).unwrap());
        assert_eq!(command("f2"), Some(Command::Scenario(0)));
        assert_eq!(command("f4"), Some(Command::Scenario(2)));
        assert_eq!(command("f12"), Some(Command::ToggleOverlay));
        assert_eq!(command("a"), None);
        assert_eq!(command("ctrl-f2"), None);
    }
}
