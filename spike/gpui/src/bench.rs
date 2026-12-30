//! The benchmark of `spike/shared/README.md`, advanced once per frame.

use crate::board::View;
use serde::Serialize;
use std::{
    f32::consts::PI,
    path::PathBuf,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const SWITCH_EVERY: f32 = 0.3;
const TRANSITIONS: usize = 30;

/// Name and length in seconds.
const PHASES: [(&str, f32); 7] = [
    ("warmup", 2.0),
    ("s1", 5.0),
    ("s2", 5.0),
    ("s3", 5.0),
    ("zoom", 5.0),
    ("switch", 9.0),
    ("idle", 5.0),
];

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

#[derive(Serialize)]
struct Report {
    app: &'static str,
    width: u32,
    height: u32,
    startup_ms: f64,
    phases: Vec<Phase>,
    transitions: Vec<Transition>,
}

/// What the application must do for this frame.
pub enum Step {
    /// Draw this view; first switch to the scenario if there is one.
    Draw(View, Option<usize>),
    /// Stop drawing and call `finish` after this time.
    Idle(Duration),
}

pub struct Bench {
    file: PathBuf,
    report: Report,
    phase: usize,
    phase_started: Instant,
    last_frame: Option<Instant>,
    switches: usize,
    /// Request time of a transition whose latency is not known yet.
    pending: Option<Instant>,
}

fn unix_ms() -> f64 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    now.unwrap_or_default().as_secs_f64() * 1000.0
}

fn ms(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.0
}

impl Bench {
    pub fn new(file: PathBuf, viewport: (f32, f32), startup_ms: f64) -> Self {
        let mut bench = Self {
            file,
            report: Report {
                app: "gpui",
                width: viewport.0 as u32,
                height: viewport.1 as u32,
                startup_ms,
                phases: Vec::new(),
                transitions: Vec::new(),
            },
            phase: 0,
            phase_started: Instant::now(),
            last_frame: None,
            switches: 0,
            pending: None,
        };
        bench.begin_phase(0, Instant::now());
        bench
    }

    fn begin_phase(&mut self, phase: usize, now: Instant) {
        let time = unix_ms();
        if let Some(last) = self.report.phases.last_mut() {
            last.end_unix_ms = time;
        }
        self.phase = phase;
        self.phase_started = now;
        self.last_frame = None;
        self.report.phases.push(Phase {
            name: PHASES[phase].0,
            start_unix_ms: time,
            end_unix_ms: time,
            frames: 0,
            intervals_ms: Vec::new(),
            work_ms: Vec::new(),
        });
    }

    fn current(&mut self) -> &mut Phase {
        self.report.phases.last_mut().expect("a phase has begun")
    }

    /// Called at the start of every frame.
    pub fn step(&mut self, now: Instant) -> Step {
        if let Some(requested) = self.pending.take()
            && let Some(transition) = self.report.transitions.last_mut()
        {
            transition.latency_ms = ms(now - requested);
        }
        let mut entered = false;
        if (now - self.phase_started).as_secs_f32() >= PHASES[self.phase].1 {
            self.begin_phase(self.phase + 1, now);
            entered = true;
        }
        let (name, length) = PHASES[self.phase];
        if name == "idle" {
            return Step::Idle(Duration::from_secs_f32(length));
        }

        if let Some(last) = self.last_frame.replace(now) {
            self.current().intervals_ms.push(ms(now - last));
        }
        let t = (now - self.phase_started).as_secs_f32();
        let scenario = |n: usize| entered.then_some(n);
        match name {
            "zoom" => {
                let zoom = 2.0 - (2.0 * PI * t / 5.0).cos();
                Step::Draw(
                    View {
                        zoom,
                        ..View::default()
                    },
                    scenario(0),
                )
            }
            "switch" => {
                let due = self.switches < TRANSITIONS && t >= self.switches as f32 * SWITCH_EVERY;
                let to = due.then(|| {
                    self.switches += 1;
                    self.switches % 3
                });
                Step::Draw(View::default(), to)
            }
            _ => Step::Draw(View::default(), scenario(self.phase.saturating_sub(1))),
        }
    }

    /// Pan of the current phase, in board units.
    pub fn pan(&self, now: Instant) -> (f32, f32) {
        if !matches!(PHASES[self.phase].0, "s1" | "s2" | "s3") {
            return (0.0, 0.0);
        }
        let t = (now - self.phase_started).as_secs_f32();
        (40.0 * (PI * t).sin(), 20.0 * (PI * t).cos())
    }

    pub fn switched(&mut self, to: usize, changed: usize, requested: Instant, update: Duration) {
        if PHASES[self.phase].0 == "switch" {
            self.report.transitions.push(Transition {
                to: to + 1,
                changed_elements: changed,
                update_ms: ms(update),
                latency_ms: 0.0,
            });
            self.pending = Some(requested);
        }
    }

    pub fn frame_painted(&mut self) {
        self.current().frames += 1;
    }

    pub fn frame_presented(&mut self, work: Duration) {
        self.current().work_ms.push(ms(work));
    }

    pub fn finish(&mut self) -> Result<(), String> {
        self.current().end_unix_ms = unix_ms();
        self.report.phases.retain(|p| p.name != "warmup");
        let json = serde_json::to_string(&self.report).map_err(|e| e.to_string())?;
        std::fs::write(&self.file, json).map_err(|e| format!("{}: {e}", self.file.display()))
    }
}
