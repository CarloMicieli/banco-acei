//! The benchmark of the shared contract: a script driven by the frame clock, and its report.

use std::{
    f32::consts::PI,
    fs,
    path::PathBuf,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use serde::Serialize;

const PHASES: [(&str, f32); 7] =
    [("warmup", 2.0), ("s1", 5.0), ("s2", 5.0), ("s3", 5.0), ("zoom", 5.0), ("switch", 9.0), ("idle", 5.0)];
const TRANSITIONS: usize = 30;
const TRANSITION_EVERY: f32 = 0.3;

#[derive(Serialize)]
struct Report {
    app: &'static str,
    width: u32,
    height: u32,
    startup_ms: f64,
    phases: Vec<Phase>,
    transitions: Vec<Transition>,
}

#[derive(Serialize)]
struct Phase {
    name: &'static str,
    start_unix_ms: f64,
    end_unix_ms: f64,
    frames: usize,
    intervals_ms: Vec<f64>,
    work_ms: Vec<f64>,
}

#[derive(Serialize)]
struct Transition {
    to: usize,
    changed_elements: usize,
    update_ms: f64,
    latency_ms: f64,
}

/// What the application must show in this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    /// Scenario to show (index).
    pub scenario: usize,
    /// Pan in board units.
    pub pan: [f32; 2],
    pub zoom: f32,
    /// Ask for the next frame at once, or only after this time (the idle phase).
    pub next_frame: Option<Duration>,
    /// The scenario change is one of the measured transitions.
    pub measured: bool,
}

pub struct Bench {
    path: PathBuf,
    /// Index in `PHASES`, and when it began.
    phase: Option<(usize, Instant)>,
    last_frame: Option<Instant>,
    /// Transition whose first frame was painted: the next frame start ends its latency.
    waiting: Option<Instant>,
    report: Report,
}

fn unix_ms() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs_f64() * 1000.0
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

impl Bench {
    pub fn new(path: PathBuf) -> Self {
        let report =
            Report { app: "egui", width: 0, height: 0, startup_ms: 0.0, phases: vec![], transitions: vec![] };
        Self { path, phase: None, last_frame: None, waiting: None, report }
    }

    pub fn start(&mut self, viewport: [f32; 2], startup: Duration) {
        (self.report.width, self.report.height) = (viewport[0] as u32, viewport[1] as u32);
        self.report.startup_ms = ms(startup);
    }

    /// Call at the start of every frame. `previous_work_ms` belongs to the frame before.
    /// Returns `None` when the benchmark is over.
    pub fn frame(&mut self, now: Instant, previous_work_ms: Option<f32>) -> Option<Step> {
        if let Some(requested) = self.waiting.take()
            && let Some(transition) = self.report.transitions.last_mut()
        {
            transition.latency_ms = ms(now - requested);
        }
        let current = self.report.phases.last_mut();
        if let (Some(phase), Some(work)) = (current, previous_work_ms.filter(|_| self.last_frame.is_some())) {
            phase.work_ms.push(work as f64);
        }

        let (mut index, mut began) = self.phase.unwrap_or((0, now));
        let mut entered = self.phase.is_none();
        if (now - began).as_secs_f32() >= PHASES[index].1 {
            if let Some(phase) = self.report.phases.last_mut() {
                phase.end_unix_ms = unix_ms();
            }
            (index, began, entered) = (index + 1, now, true);
        }
        let &(name, length) = PHASES.get(index)?;
        self.phase = Some((index, began));
        if entered {
            let start_unix_ms = unix_ms();
            self.report.phases.push(Phase {
                name,
                start_unix_ms,
                end_unix_ms: 0.0,
                frames: 0,
                intervals_ms: Vec::with_capacity(4096),
                work_ms: Vec::with_capacity(4096),
            });
        }
        let phase = self.report.phases.last_mut()?;
        phase.frames += 1;
        if let Some(last) = self.last_frame.replace(now)
            && !entered
        {
            phase.intervals_ms.push(ms(now - last));
        }
        Some(step(name, (now - began).as_secs_f32(), length))
    }

    /// Record a measured transition, applied in the current frame.
    pub fn transition(&mut self, to: usize, changed_elements: usize, requested: Instant, update: Duration) {
        self.report.transitions.push(Transition {
            to: to + 1,
            changed_elements,
            update_ms: ms(update),
            latency_ms: 0.0,
        });
        self.waiting = Some(requested);
    }

    pub fn write(&mut self) -> Result<(), String> {
        self.report.phases.retain(|p| p.name != "warmup");
        let json = serde_json::to_string(&self.report).map_err(|e| e.to_string())?;
        fs::write(&self.path, json).map_err(|e| format!("{}: {e}", self.path.display()))
    }
}

fn step(phase: &str, t: f32, length: f32) -> Step {
    let still =
        Step { scenario: 0, pan: [0.0; 2], zoom: 1.0, next_frame: Some(Duration::ZERO), measured: false };
    let moving = |scenario| Step { scenario, pan: [40.0 * (PI * t).sin(), 20.0 * (PI * t).cos()], ..still };
    match phase {
        "s1" => moving(0),
        "s2" => moving(1),
        "s3" => moving(2),
        "zoom" => Step { zoom: 2.0 - (2.0 * PI * t / 5.0).cos(), ..still },
        "switch" => {
            let done = ((t / TRANSITION_EVERY) as usize).min(TRANSITIONS - 1) + 1;
            Step { scenario: done % 3, measured: true, ..still }
        }
        "idle" => Step { next_frame: Some(Duration::from_secs_f32((length - t).max(0.0))), ..still },
        _ => still,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switch_phase_has_thirty_transitions_in_order() {
        let mut shown = vec![];
        for frame in 0..540 {
            let s = step("switch", frame as f32 / 60.0, 9.0);
            if shown.last() != Some(&s.scenario) {
                shown.push(s.scenario);
            }
        }
        assert_eq!(shown.len(), TRANSITIONS);
        assert_eq!(shown[..4], [1, 2, 0, 1]);
    }

    #[test]
    fn zoom_runs_from_one_to_three_and_back() {
        for (t, zoom) in [(0.0, 1.0), (2.5, 3.0), (5.0, 1.0)] {
            assert!((step("zoom", t, 5.0).zoom - zoom).abs() < 1e-4);
        }
    }
}
