//! ACEI control panel spike on GPUI. See README.md.

mod assets;
mod bench;
mod board;
mod diagnostics;
mod input;
mod render;
mod scenario;
#[cfg(feature = "screenshot")]
mod screenshot;

use assets::Assets;
use bench::{Bench, Step};
use board::{Board, View, fit_scale};
use diagnostics::{FrameStats, OverlayInfo};
use gpui::{
    App, Context, FocusHandle, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels,
    Point, Render, ScrollEvent, TextRenderingMode, Window, WindowBounds, WindowOptions, canvas,
    div, point, prelude::*, px, rgb, size,
};
use input::Command;
use render::Painter;
use scenario::Scenarios;
use std::{
    borrow::Cow,
    path::PathBuf,
    time::{Duration, Instant},
};

/// The shared data: `ACEI_SHARED`, or `spike/shared` of the source tree this was built from.
pub fn shared_dir() -> PathBuf {
    std::env::var_os("ACEI_SHARED").map_or_else(
        || PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../shared")),
        PathBuf::from,
    )
}

struct Args {
    size: Option<(f32, f32)>,
    fullscreen: bool,
    scenario: usize,
    bench: Option<PathBuf>,
    #[cfg(feature = "screenshot")]
    screenshot: Option<PathBuf>,
}

impl Args {
    fn parse() -> Result<Self, String> {
        let mut args = Args {
            size: None,
            fullscreen: false,
            scenario: 0,
            bench: None,
            #[cfg(feature = "screenshot")]
            screenshot: None,
        };
        let mut input = std::env::args().skip(1);
        while let Some(name) = input.next() {
            let mut value = || input.next().ok_or(format!("{name} needs a value"));
            match name.as_str() {
                "--size" => {
                    let value = value()?;
                    let parsed = value
                        .split_once('x')
                        .and_then(|(w, h)| Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?)))
                        .filter(|(w, h)| *w > 0 && *h > 0)
                        .ok_or(format!("bad size {value}, expected WxH"))?;
                    args.size = Some((parsed.0 as f32, parsed.1 as f32));
                }
                "--fullscreen" => args.fullscreen = true,
                "--scenario" => {
                    let value = value()?;
                    args.scenario = match value.as_str() {
                        "1" => 0,
                        "2" => 1,
                        "3" => 2,
                        _ => return Err(format!("no scenario {value}")),
                    };
                }
                "--bench" => args.bench = Some(value()?.into()),
                #[cfg(feature = "screenshot")]
                "--screenshot" => args.screenshot = Some(value()?.into()),
                _ => return Err(format!("unknown argument {name}")),
            }
        }
        Ok(args)
    }
}

pub struct Panel {
    painter: Painter,
    scenarios: Scenarios,
    scenario: usize,
    view: View,
    /// Position of the mouse at the last step of a drag.
    drag: Option<Point<Pixels>>,
    overlay: bool,
    stats: FrameStats,
    focus: FocusHandle,

    started: Instant,
    /// Requested physical size of the window; only enforced until the start is complete.
    wanted_size: Option<(f32, f32)>,
    /// Scale factor at which that size was last asked for.
    resized_for: Option<f32>,
    /// End and size of the last frame while starting.
    first_frame: Option<(Instant, (f32, f32))>,
    startup_ms: Option<f64>,
    frame_start: Option<Instant>,
    frame_scheduled: bool,
    refine_scheduled: bool,
    bench_file: Option<PathBuf>,
    bench: Option<Bench>,
}

fn viewport(window: &Window) -> (f32, f32) {
    let (size, scale) = (window.viewport_size(), window.scale_factor());
    (
        (f32::from(size.width) * scale).round(),
        (f32::from(size.height) * scale).round(),
    )
}

fn read_fonts() -> Result<Vec<Vec<u8>>, String> {
    let read = |name| {
        let path = shared_dir().join("fonts").join(name);
        std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
    };
    ["FiraSansCondensed-Bold.otf", "FiraSansCondensed-Medium.otf"]
        .map(read)
        .into_iter()
        .collect()
}

impl Panel {
    pub fn new(
        scenario: usize,
        started: Instant,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<Self, String> {
        let fonts = read_fonts()?;
        // Coloured subpixel antialiasing would tint the black labels.
        cx.set_text_rendering_mode(TextRenderingMode::Grayscale);
        let shared = shared_dir();
        let board = Board::load(&shared)?;
        let scenarios = Scenarios::load(&shared, &board)?;
        if scenario >= scenarios.list.len() {
            return Err(format!("no scenario {}", scenario + 1));
        }
        let assets = Assets::load(&shared, &scenarios.assets)?;
        cx.text_system()
            .add_fonts(fonts.into_iter().map(Cow::Owned).collect())
            .map_err(|e| e.to_string())?;
        let painter = Painter::new(&board, &scenarios, scenario, assets, window)?;
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let panel = Self {
            painter,
            scenarios,
            scenario,
            view: View::default(),
            drag: None,
            overlay: false,
            stats: FrameStats::default(),
            focus,
            started,
            wanted_size: None,
            resized_for: None,
            first_frame: None,
            startup_ms: None,
            frame_start: None,
            frame_scheduled: false,
            refine_scheduled: false,
            bench_file: None,
            bench: None,
        };
        panel.update_title(window);
        Ok(panel)
    }

    fn update_title(&self, window: &mut Window) {
        let name = &self.scenarios.list[self.scenario].name;
        window.set_window_title(&format!("ACEI Genova Rivarolo - {name}"));
    }

    fn switch_to(&mut self, scenario: usize, window: &mut Window) {
        let requested = Instant::now();
        let mut changed = 0;
        for (element, asset) in self.scenarios.diff(self.scenario, scenario) {
            self.painter.set_element(element, asset);
            changed += 1;
        }
        self.scenario = scenario;
        let update = requested.elapsed();
        if let Some(bench) = &mut self.bench {
            bench.switched(scenario, changed, requested, update);
        }
        self.update_title(window);
    }

    fn run_command(&mut self, command: Command, window: &mut Window, cx: &mut Context<Self>) {
        match command {
            Command::Scenario(n) if n >= self.scenarios.list.len() || n == self.scenario => return,
            Command::Scenario(n) => self.switch_to(n, window),
            Command::ToggleOverlay => {
                self.overlay = !self.overlay;
                self.stats.reset();
            }
            Command::ResetView => self.view = View::default(),
        }
        cx.notify();
    }

    /// Start of a frame of continuous redraw.
    fn frame(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = Instant::now();
        self.frame_scheduled = false;
        self.frame_start = Some(now);
        self.stats.frame_started(now);
        if let Some(bench) = &mut self.bench {
            match bench.step(now) {
                Step::Draw(mut view, scenario) => {
                    let pan = bench.pan(now);
                    let scale = fit_scale(self.painter.board_size, viewport(window)) * view.zoom;
                    view.pan = (pan.0 * scale, pan.1 * scale);
                    self.view = view;
                    if let Some(scenario) = scenario {
                        self.switch_to(scenario, window);
                    }
                }
                Step::Idle(length) => {
                    self.finish_after(length, cx);
                    return;
                }
            }
        }
        cx.notify();
    }

    fn finish_after(&self, length: Duration, cx: &mut Context<Self>) {
        cx.spawn(async move |panel, cx| {
            cx.background_executor().timer(length).await;
            let _ = panel.update(cx, |panel, cx| {
                if let Some(Err(error)) = panel.bench.as_mut().map(Bench::finish) {
                    eprintln!("{error}");
                    std::process::exit(1);
                }
                cx.quit();
            });
        })
        .detach();
    }

    fn is_continuous(&self) -> bool {
        self.overlay || self.bench.is_some()
    }

    fn schedule_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.frame_scheduled {
            self.frame_scheduled = true;
            cx.on_next_frame(window, |panel, window, cx| panel.frame(window, cx));
        }
    }

    fn paint(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let start = self.frame_start.take().unwrap_or_else(Instant::now);
        let viewport = viewport(window);
        let transform = self.view.transform(self.painter.board_size, viewport);
        let painted = self.painter.paint(transform, viewport, window);
        self.paint_scenario_name(viewport, window, cx);
        if self.overlay {
            let info = OverlayInfo {
                sprites: painted.sprites,
                viewport,
                zoom: self.view.zoom,
                scenario: &self.scenarios.list[self.scenario].name,
            };
            diagnostics::paint_overlay(&self.stats, &info, window, cx);
        }
        if let Some(bench) = &mut self.bench {
            bench.frame_painted();
        }

        if self.is_continuous() {
            self.schedule_frame(window, cx);
        } else if painted.needs_refine && !self.refine_scheduled {
            self.refine_scheduled = true;
            cx.spawn(async move |panel, cx| {
                cx.background_executor()
                    .timer(render::REFINE_INTERVAL)
                    .await;
                let _ = panel.update(cx, |panel, cx| {
                    panel.refine_scheduled = false;
                    cx.notify();
                });
            })
            .detach();
        }

        if self.startup_ms.is_none() || self.is_continuous() {
            // Runs when GPUI returns to its event loop: the frame has then been submitted.
            cx.spawn_in(window, async move |panel, cx| {
                let end = Instant::now();
                let _ = panel.update_in(cx, |panel, window, cx| {
                    panel.presented(end - start, end, window, cx)
                });
            })
            .detach();
        }
    }

    fn presented(
        &mut self,
        work: Duration,
        end: Instant,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.stats.work_ms = work.as_secs_f32() * 1000.0;
        if let Some(bench) = &mut self.bench {
            bench.frame_presented(work);
        }
        if self.startup_ms.is_none() {
            self.first_frame = Some((end, viewport(window)));
            cx.on_next_frame(window, |panel, window, cx| panel.check_started(window, cx));
        }
    }

    /// Called one frame later. Wayland tells the scale of the display only after
    /// the window exists, so the first frame may turn out to have had the wrong size.
    fn check_started(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let viewport = viewport(window);
        let Some((end, painted)) = self.first_frame else {
            return;
        };
        let right_size = self.wanted_size.is_none_or(|wanted| wanted == viewport);
        // After asking for the size there is nothing to wait for but the compositor.
        if self.startup_ms.is_some() || painted != viewport || !right_size {
            cx.notify();
            return;
        }
        let startup_ms = (end - self.started).as_secs_f64() * 1000.0;
        self.startup_ms = Some(startup_ms);
        if let Some(file) = self.bench_file.take() {
            self.bench = Some(Bench::new(file, viewport, startup_ms));
            self.schedule_frame(window, cx);
        }
    }

    /// Small, in the free band under the board. Without a band only the window title shows it.
    fn paint_scenario_name(&self, viewport: (f32, f32), window: &mut Window, cx: &mut App) {
        const HEIGHT: f32 = 20.0;
        let scale = window.scale_factor();
        let board = self.painter.board_size;
        let band = (viewport.1 - board.1 * fit_scale(board, viewport)) / 2.0 / scale;
        if band < HEIGHT || self.view != View::default() && self.bench.is_none() {
            return;
        }
        let origin = point(px(10.0), px(viewport.1 / scale - HEIGHT));
        let name = &self.scenarios.list[self.scenario].name;
        render::paint_ui_text(name, origin, 13.0, rgb(0x404040).into(), window, cx);
    }

    fn fit_window(&mut self, window: &mut Window) {
        let scale = window.scale_factor();
        if let Some((width, height)) = self.wanted_size
            && self.startup_ms.is_none()
            && viewport(window) != (width, height)
            && self.resized_for != Some(scale)
        {
            self.resized_for = Some(scale);
            window.resize(size(px(width / scale), px(height / scale)));
        }
    }
}

impl Render for Panel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.frame_start.is_none() {
            self.frame_start = Some(Instant::now());
        }
        self.fit_window(window);
        let panel = cx.entity();
        div()
            .size_full()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|panel, event: &KeyDownEvent, window, cx| {
                if !event.is_held
                    && let Some(command) = input::command_for(&event.keystroke)
                {
                    panel.run_command(command, window, cx);
                }
            }))
            .on_scroll(cx.listener(|panel, event: &ScrollEvent, window, cx| {
                let scale = window.scale_factor();
                let cursor = (
                    f32::from(event.position.x) * scale,
                    f32::from(event.position.y) * scale,
                );
                let factor = input::wheel_zoom(&event.delta);
                panel.view.zoom_at(factor, cursor, viewport(window));
                cx.notify();
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|panel, event: &MouseDownEvent, _, _| {
                    panel.drag = Some(event.position)
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|panel, _, _, _| panel.drag = None),
            )
            .on_mouse_move(cx.listener(|panel, event: &MouseMoveEvent, window, cx| {
                if event.pressed_button != Some(MouseButton::Left) {
                    panel.drag = None;
                }
                if let Some(last) = panel.drag {
                    let scale = window.scale_factor();
                    let moved = event.position - last;
                    panel.view.pan.0 += f32::from(moved.x) * scale;
                    panel.view.pan.1 += f32::from(moved.y) * scale;
                    panel.drag = Some(event.position);
                    cx.notify();
                }
            }))
            .child(
                canvas(
                    |_, _, _| (),
                    move |_, _, window, cx| panel.update(cx, |panel, cx| panel.paint(window, cx)),
                )
                .size_full(),
            )
    }
}

fn fail(error: impl std::fmt::Display) -> ! {
    eprintln!("acei-gpui: {error}");
    std::process::exit(1)
}

fn main() {
    let started = Instant::now();
    let args = Args::parse().unwrap_or_else(|e| fail(e));
    #[cfg(feature = "screenshot")]
    if let Some(file) = &args.screenshot {
        let size = args.size.unwrap_or((1920.0, 1080.0));
        screenshot::save(file, size, args.scenario).unwrap_or_else(|e| fail(e));
        return;
    }

    gpui_platform::application().run(move |cx: &mut App| {
        let wanted = args.size.unwrap_or((1920.0, 1080.0));
        let bounds = gpui::Bounds::centered(None, size(px(wanted.0), px(wanted.1)), cx);
        let options = WindowOptions {
            window_bounds: Some(if args.fullscreen {
                WindowBounds::Fullscreen(bounds)
            } else {
                WindowBounds::Windowed(bounds)
            }),
            app_id: Some("acei-gpui".into()),
            // By default GPUI draws a window without focus at 30 frames per second.
            inactive_frame_interval: None,
            low_power_frame_interval: None,
            thermal_frame_interval: None,
            ..Default::default()
        };
        let window = cx.open_window(options, move |window, cx| {
            cx.new(|cx| {
                let mut panel =
                    Panel::new(args.scenario, started, window, cx).unwrap_or_else(|e| fail(e));
                panel.wanted_size = (!args.fullscreen).then_some(wanted);
                panel.bench_file = args.bench;
                panel
            })
        });
        cx.spawn(async move |_| {
            if let Err(error) = window.await {
                fail(error);
            }
        })
        .detach();
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        cx.activate(true);
    });
}
