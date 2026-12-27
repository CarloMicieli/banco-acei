//! Keyboard and mouse, turned into actions.

use egui::{Event, InputState, Key, MouseWheelUnit};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Scenario(usize),
    ToggleOverlay,
    ResetView,
    /// Factor, and cursor position in points.
    Zoom(f32, [f32; 2]),
    /// Movement in points.
    Pan([f32; 2]),
}

/// Zoom factor of one wheel step.
const WHEEL_STEP: f32 = 1.15;

pub fn actions(input: &InputState, mut act: impl FnMut(Action)) {
    for event in &input.events {
        match event {
            Event::Key { key, pressed: true, repeat: false, .. } => match key {
                Key::F2 => act(Action::Scenario(0)),
                Key::F3 => act(Action::Scenario(1)),
                Key::F4 => act(Action::Scenario(2)),
                Key::F5 => act(Action::ResetView),
                Key::F12 => act(Action::ToggleOverlay),
                _ => {}
            },
            Event::MouseWheel { unit, delta, .. } => {
                let steps = match unit {
                    MouseWheelUnit::Line => delta.y,
                    MouseWheelUnit::Point => delta.y / 50.0,
                    MouseWheelUnit::Page => delta.y * 5.0,
                };
                if let Some(cursor) = input.pointer.latest_pos()
                    && steps != 0.0
                {
                    act(Action::Zoom(WHEEL_STEP.powf(steps), cursor.into()));
                }
            }
            _ => {}
        }
    }
    let delta = input.pointer.delta();
    if input.pointer.primary_down() && delta != egui::Vec2::ZERO {
        act(Action::Pan(delta.into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Modifiers, PointerButton, RawInput, pos2, vec2};

    fn run(ctx: &egui::Context, events: Vec<Event>) -> Vec<Action> {
        let mut result = vec![];
        let input = RawInput { events, ..Default::default() };
        let _ = ctx.run_ui(input, |ui| ui.input(|i| actions(i, |a| result.push(a))));
        result
    }

    fn key(key: Key) -> Event {
        Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }
    }

    #[test]
    fn function_keys() {
        let ctx = egui::Context::default();
        let keys = [Key::F2, Key::F3, Key::F4, Key::F5, Key::F12, Key::F6];
        assert_eq!(
            run(&ctx, keys.map(key).to_vec()),
            [
                Action::Scenario(0),
                Action::Scenario(1),
                Action::Scenario(2),
                Action::ResetView,
                Action::ToggleOverlay
            ]
        );
    }

    #[test]
    fn drag_pans_only_with_the_button_down() {
        let ctx = egui::Context::default();
        assert_eq!(run(&ctx, vec![Event::PointerMoved(pos2(10.0, 10.0))]), []);
        let press = Event::PointerButton {
            pos: pos2(10.0, 10.0),
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        };
        assert_eq!(run(&ctx, vec![press]), []);
        let moved = run(&ctx, vec![Event::PointerMoved(pos2(15.0, 7.0))]);
        assert_eq!(moved, [Action::Pan(vec2(5.0, -3.0).into())]);
    }
}
