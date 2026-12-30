//! ACEI control panel (Genova Rivarolo): rendering spike with egui and eframe.

mod app;
mod assets;
mod atlas;
mod bench;
mod board;
mod diagnostics;
mod input;
mod render;
mod scenarios;
mod scene;

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::ExitCode,
    time::{Duration, Instant},
};

use eframe::{egui, egui_wgpu, wgpu};

use app::{App, Options, TITLE};
use assets::Assets;
use board::{Board, load_json};
use render::{MAX_ZOOM, MIN_ZOOM, View};
use scenarios::Scenarios;
use scene::Scene;

const USAGE: &str = "usage: acei-egui [options]
  --size WxH         window content size in physical pixels (default 1920x1080)
  --fullscreen
  --scenario N       1, 2 or 3
  --bench FILE       run the benchmark, write FILE, exit
Extras, not in the shared contract:
  --no-vsync         do not wait for the display
  --screenshot FILE  save the window's framebuffer as PNG, exit
  --delay S          seconds before the screenshot (default 1)
  --zoom Z           initial zoom
  --pan X,Y          initial pan in physical pixels
  --overlay          start with the diagnostic overlay open";

/// Print a message if `ACEI_LOG` is set.
fn log(message: std::fmt::Arguments) {
    if env::var_os("ACEI_LOG").is_some() {
        eprintln!("{message}");
    }
}

fn parse_pair(text: &str, separator: char) -> Option<[f32; 2]> {
    let (a, b) = text.split_once(separator)?;
    Some([a.parse().ok()?, b.parse().ok()?])
}

fn parse_options(mut args: impl Iterator<Item = String>) -> Result<Options, String> {
    let mut options = Options {
        size: None,
        fullscreen: false,
        scenario: 0,
        bench: None,
        screenshot: None,
        delay: Duration::from_secs(1),
        view: View::default(),
        overlay: false,
        vsync: true,
    };
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or(format!("{arg} needs a value"));
        let invalid = |v: &str| format!("invalid value: {v}");
        match arg.as_str() {
            "--size" => {
                let v = value()?;
                let size = parse_pair(&v, 'x').filter(|s| s.iter().all(|v| (1.0..=8192.0).contains(v)));
                options.size = Some(size.ok_or_else(|| invalid(&v))?);
            }
            "--fullscreen" => options.fullscreen = true,
            "--scenario" => {
                let v = value()?;
                let n = v.parse::<usize>().ok().filter(|n| (1..=3).contains(n));
                options.scenario = n.ok_or_else(|| invalid(&v))? - 1;
            }
            "--bench" => options.bench = Some(value()?.into()),
            "--screenshot" => options.screenshot = Some(value()?.into()),
            "--delay" => {
                let v = value()?;
                let delay = v.parse().ok().and_then(|s| Duration::try_from_secs_f32(s).ok());
                options.delay = delay.ok_or_else(|| invalid(&v))?;
            }
            "--zoom" => {
                let v = value()?;
                let zoom = v.parse::<f32>().ok().filter(|z| (MIN_ZOOM..=MAX_ZOOM).contains(z));
                options.view.zoom = zoom.ok_or_else(|| invalid(&v))?;
            }
            "--pan" => {
                let v = value()?;
                options.view.pan = parse_pair(&v, ',').ok_or_else(|| invalid(&v))?;
            }
            "--overlay" => options.overlay = true,
            "--no-vsync" => options.vsync = false,
            _ => return Err(USAGE.into()),
        }
    }
    Ok(options)
}

fn shared_dir() -> PathBuf {
    env::var_os("ACEI_SHARED")
        .map_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../shared"), PathBuf::from)
}

fn load(shared: &Path) -> Result<(Board, Scenarios, Scene), String> {
    let board: Board = load_json(&shared.join("board.json"))?;
    let assets = Assets::load(shared)?;
    let scenarios =
        Scenarios::new(&load_json(&shared.join("scenarios.json"))?, &board.elements, |n| assets.id(n))?;
    let scene = Scene::new(assets, &board, &scenarios)?;
    Ok((board, scenarios, scene))
}

fn run(started: Instant) -> Result<(), String> {
    let options = parse_options(env::args().skip(1))?;
    let shared = shared_dir();
    let (board, scenarios, scene) = load(&shared)?;
    let font = fs::read(shared.join("fonts/FiraSansCondensed-Medium.otf")).map_err(|e| e.to_string())?;

    // Points, so the size is only right on a display of scale 1; `App` corrects it.
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(TITLE)
        .with_app_id("acei-egui")
        .with_fullscreen(options.fullscreen);
    viewport = viewport.with_inner_size(options.size.unwrap_or([1920.0, 1080.0]));
    let mut native = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Wgpu,
        dithering: false,
        system_font_fallback: false,
        ..Default::default()
    };
    if !options.vsync {
        native.wgpu_options.surface = egui_wgpu::SurfaceConfig {
            present_mode: wgpu::PresentMode::AutoNoVsync,
            ..native.wgpu_options.surface
        };
    }
    eframe::run_native(
        TITLE,
        native,
        Box::new(move |cc| {
            if let Some(state) = &cc.wgpu_render_state {
                log(format_args!("adapter: {:?}", state.adapter.get_info()));
            }
            Ok(Box::new(App::new(&cc.egui_ctx, &options, board, scenarios, scene, font, started)?))
        }),
    )
    .map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    let started = Instant::now();
    match run(started) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_data_loads_completely() {
        let (board, scenarios, scene) = load(&shared_dir()).unwrap();
        assert_eq!(
            scene.items.len(),
            board.sprites.len() + board.texts.iter().filter(|t| !t.text.is_empty()).count()
        );
        assert_eq!(scenarios.labels.len(), 3);
        assert!(scenarios.changes(0, 0).is_empty());
        assert!(!scenarios.changes(0, 1).is_empty());
    }

    #[test]
    fn applying_changes_equals_a_fresh_start() {
        let (_, scenarios, scene) = load(&shared_dir()).unwrap();
        let mut slots = scene.initial_slots(&scenarios.assets[0]);
        for (from, to) in [(0, 1), (1, 2), (2, 0), (0, 2), (2, 1)] {
            scene.apply(&mut slots, scenarios.changes(from, to));
            assert_eq!(slots, scene.initial_slots(&scenarios.assets[to]));
        }
    }

    #[test]
    fn command_line() {
        let parse = |s: &str| parse_options(s.split_whitespace().map(String::from));
        let o = parse("--size 3840x2160 --scenario 3").unwrap();
        assert_eq!((o.size, o.scenario), (Some([3840.0, 2160.0]), 2));
        for bad in ["--size 10", "--scenario 4", "--scenario", "--what"] {
            assert!(parse(bad).is_err());
        }
    }
}
