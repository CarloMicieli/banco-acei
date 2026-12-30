//! The application: owns the state and connects the modules in every frame.

use std::{
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

use egui::{Align2, Color32, Context, FontId, LayerId, ViewportCommand};

use crate::{
    atlas::AtlasCache,
    bench::Bench,
    board::Board,
    diagnostics::{FrameStats, Overlay, paint_overlay},
    input::{Action, actions},
    render::{Renderer, View, fit_scale},
    scenarios::Scenarios,
    scene::Scene,
};

pub const TITLE: &str = "ACEI - Genova Rivarolo (egui)";
/// Height of the letterbox band (physical pixels) needed for the scenario name.
const MIN_BAND: f32 = 32.0;
/// The compositor may refuse the wanted size: go on after this time.
const SIZE_TIMEOUT: Duration = Duration::from_secs(2);
const SIZE_RETRY: Duration = Duration::from_millis(30);

pub struct Options {
    /// Wanted content size in physical pixels.
    pub size: Option<[f32; 2]>,
    pub fullscreen: bool,
    pub scenario: usize,
    pub bench: Option<PathBuf>,
    pub screenshot: Option<PathBuf>,
    pub delay: Duration,
    pub view: View,
    pub overlay: bool,
    pub vsync: bool,
}

pub struct App {
    board_size: [f32; 2],
    scenarios: Scenarios,
    scene: Arc<Scene>,
    renderer: Renderer,
    atlases: AtlasCache,
    /// Slot shown by every item of the scene.
    slots: Vec<usize>,
    scenario: usize,
    view: View,
    overlay: bool,
    stats: FrameStats,
    title: String,

    started: Instant,
    /// Process start to first complete frame.
    startup: Option<Duration>,
    painted: bool,
    /// Size still to be reached.
    wanted_size: Option<[f32; 2]>,
    size_requested: Option<Instant>,
    bench: Option<Bench>,
    screenshot: Option<PathBuf>,
    screenshot_delay: Duration,
    screenshot_at: Option<Instant>,
}

impl App {
    pub fn new(
        ctx: &Context,
        options: &Options,
        board: Board,
        scenarios: Scenarios,
        scene: Scene,
        font: Vec<u8>,
        started: Instant,
    ) -> Result<Self, String> {
        let mut fonts = egui::FontDefinitions::empty();
        fonts.font_data.insert("fira".into(), Arc::new(egui::FontData::from_owned(font)));
        fonts.families.insert(egui::FontFamily::Proportional, vec!["fira".into()]);
        fonts.families.insert(egui::FontFamily::Monospace, vec!["fira".into()]);
        ctx.set_fonts(fonts);
        // Ctrl +/- would change egui's own scale; the board has its own zoom.
        ctx.options_mut(|o| o.zoom_with_keyboard = false);

        let scene = Arc::new(scene);
        let scenario = if options.bench.is_some() { 0 } else { options.scenario };
        Ok(Self {
            board_size: [board.width, board.height],
            slots: scene.initial_slots(&scenarios.assets[scenario]),
            renderer: Renderer::new(&board)?,
            atlases: AtlasCache::new(scene.clone()),
            scenarios,
            scene,
            scenario,
            view: options.view,
            overlay: options.overlay,
            stats: Default::default(),
            title: TITLE.into(),
            started,
            startup: None,
            painted: false,
            wanted_size: options.size.filter(|_| !options.fullscreen),
            size_requested: None,
            bench: options.bench.clone().map(Bench::new),
            screenshot: options.screenshot.clone(),
            screenshot_delay: options.delay,
            screenshot_at: None,
        })
    }

    /// Show a scenario. Returns the number of elements that changed.
    fn show(&mut self, scenario: usize) -> usize {
        let changes = self.scenarios.changes(self.scenario, scenario);
        self.scene.apply(&mut self.slots, changes);
        self.scenario = scenario;
        changes.len()
    }

    /// Ask for the exact physical size, once the scale of the display is known. True when it is reached.
    fn size_reached(&mut self, ctx: &Context, viewport: [f32; 2]) -> bool {
        let Some(wanted) = self.wanted_size else { return true };
        if (0..2).all(|i| (viewport[i] - wanted[i]).abs() < 0.5) {
            self.wanted_size = None;
            return true;
        }
        if self.started.elapsed() > SIZE_TIMEOUT {
            eprintln!("window is {viewport:?} pixels, wanted {wanted:?}");
            self.wanted_size = None;
            return true;
        }
        // Mutter answers the first map with the size the window was created with, which undoes an earlier
        // request: repeat it.
        if self.size_requested.is_none_or(|at| at.elapsed() > SIZE_RETRY) {
            self.size_requested = Some(Instant::now());
            let ppp = ctx.pixels_per_point();
            ctx.send_viewport_cmd(ViewportCommand::InnerSize([wanted[0] / ppp, wanted[1] / ppp].into()));
        }
        ctx.request_repaint_after(Duration::from_millis(5));
        false
    }

    fn handle_input(&mut self, ctx: &Context, viewport: [f32; 2]) {
        let ppp = ctx.pixels_per_point();
        ctx.input(|input| {
            actions(input, |action| match action {
                Action::Scenario(n) => {
                    self.show(n);
                }
                Action::ToggleOverlay => {
                    self.overlay = !self.overlay;
                    self.stats.reset();
                }
                Action::ResetView => self.view = View::default(),
                Action::Zoom(factor, cursor) => self.view.zoom_at(factor, cursor.map(|v| v * ppp), viewport),
                Action::Pan(delta) => (0..2).for_each(|i| self.view.pan[i] += delta[i] * ppp),
            });
        });
    }

    /// Follow the benchmark script. False when it is over.
    fn run_bench(&mut self, ctx: &Context, now: Instant, work_ms: Option<f32>, viewport: [f32; 2]) -> bool {
        let Some(bench) = &mut self.bench else { return true };
        let Some(step) = bench.frame(now, work_ms) else {
            if let Err(message) = bench.write() {
                eprintln!("{message}");
                std::process::exit(1);
            }
            return false;
        };
        let units = fit_scale(self.board_size, viewport);
        self.view = View { zoom: step.zoom, pan: step.pan.map(|v| v * units) };
        if step.scenario != self.scenario {
            let requested = Instant::now();
            let changed = self.show(step.scenario);
            let update = requested.elapsed();
            if step.measured
                && let Some(bench) = &mut self.bench
            {
                bench.transition(step.scenario, changed, requested, update);
            }
        }
        if let Some(delay) = step.next_frame {
            ctx.request_repaint_after(delay);
        }
        true
    }

    /// Scenario name in the band below the board, else in the window title.
    fn show_scenario_name(&mut self, ctx: &Context, painter: &egui::Painter, viewport: [f32; 2]) {
        let name = &self.scenarios.labels[self.scenario];
        let band = (viewport[1] - self.board_size[1] * fit_scale(self.board_size, viewport)) / 2.0;
        let title = if band >= MIN_BAND {
            let position = painter.clip_rect().left_bottom() + egui::vec2(10.0, -6.0);
            painter.text(
                position,
                Align2::LEFT_BOTTOM,
                name,
                FontId::proportional(12.0),
                Color32::from_gray(60),
            );
            TITLE.into()
        } else {
            format!("{TITLE} - {name}")
        };
        if title != self.title {
            self.title.clone_from(&title);
            ctx.send_viewport_cmd(ViewportCommand::Title(title));
        }
    }

    /// Save the window's framebuffer once the exact atlas is in use, and exit.
    fn take_screenshot(&mut self, ctx: &Context, now: Instant) {
        if self.screenshot.is_none() {
            return;
        }
        let at = *self.screenshot_at.get_or_insert(now + self.screenshot_delay);
        if now < at {
            ctx.request_repaint_after(at - now);
        } else if let Some(path) = self.screenshot.take() {
            ctx.request_screenshot(move |image| {
                let bytes: Vec<u8> = image.pixels().iter().flat_map(|p| [p.r(), p.g(), p.b()]).collect();
                let (w, h) = (image.width() as u32, image.height() as u32);
                let result = image::save_buffer(&path, &bytes, w, h, image::ColorType::Rgb8);
                if let Err(error) = &result {
                    eprintln!("{}: {error}", path.display());
                }
                std::process::exit(result.is_err() as i32);
            });
            ctx.request_repaint();
        }
    }
}

impl eframe::App for App {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        self.renderer.background.to_normalized_gamma_f32()
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let now = Instant::now();
        let ctx = ui.ctx().clone();
        let work_ms = frame.info().cpu_usage.map(|s| s * 1000.0);
        self.stats.frame(now);

        let ppp = ctx.pixels_per_point();
        let size = ctx.content_rect().size() * ppp;
        let viewport = [size.x.round(), size.y.round()];
        if !self.size_reached(&ctx, viewport) {
            return;
        }
        if self.painted && self.startup.is_none() {
            // The previous call painted the first complete frame.
            let startup = now - self.started;
            self.startup = Some(startup);
            if let Some(bench) = &mut self.bench {
                bench.start(viewport, startup);
            }
        }
        if self.bench.is_none() {
            self.handle_input(&ctx, viewport);
        } else if self.startup.is_none() {
            ctx.request_repaint();
        } else if !self.run_bench(&ctx, now, work_ms, viewport) {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }

        let painter = ctx.layer_painter(LayerId::background());
        self.show_scenario_name(&ctx, &painter, viewport);
        let result =
            self.renderer.paint(&painter, &self.scene, &mut self.atlases, &self.slots, self.view, viewport);
        let info = result.unwrap_or_else(|message| {
            eprintln!("{message}");
            std::process::exit(1);
        });
        self.painted = true;
        if self.overlay {
            let overlay = Overlay {
                work_ms: work_ms.unwrap_or_default(),
                sprites: info.sprites,
                labels: info.labels,
                viewport,
                zoom: self.view.zoom,
                scenario: &self.scenarios.labels[self.scenario],
            };
            paint_overlay(&painter, &self.stats, &overlay);
            ctx.request_repaint();
        }
        self.take_screenshot(&ctx, now);
    }
}
