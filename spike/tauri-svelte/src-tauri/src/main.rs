//! Host process: command-line options, the window, and the benchmark result file.

mod options;

use options::Options;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindowBuilder};

/// Everything the frontend needs to know at start.
#[tauri::command]
fn options(options: State<'_, Options>) -> Options {
    options.inner().clone()
}

/// Writes the benchmark result and ends the program.
#[tauri::command]
fn finish(app: AppHandle, options: State<'_, Options>, result: String) -> Result<(), String> {
    let path = options.bench.as_ref().ok_or("not started with --bench")?;
    std::fs::write(path, result).map_err(|e| {
        eprintln!("cannot write {path}: {e}");
        app.exit(1);
        e.to_string()
    })?;
    app.exit(0);
    Ok(())
}

fn main() {
    let started = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock is before 1970")
        .as_secs_f64()
        * 1000.0;
    let mut opts = Options::parse(std::env::args().skip(1), started).unwrap_or_else(|message| {
        eprintln!("{message}\n{}", options::USAGE);
        std::process::exit(2);
    });

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![options, finish])
        .setup(move |app| {
            // Wayland has no "primary" monitor; the spike assumes all monitors have the same scale.
            if let Some(monitor) = app.available_monitors()?.first() {
                opts.buffer_scale = monitor.scale_factor();
                if opts.display_scale == 0.0 {
                    opts.display_scale = options::detect_display_scale(monitor);
                }
            }
            // Sizes are given in physical pixels; the window system wants logical ones.
            let (width, height) = opts.size;
            let logical = |v: u32| f64::from(v) / opts.display_scale;
            let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("ACEI panel")
                .inner_size(logical(width), logical(height))
                .fullscreen(opts.fullscreen)
                .zoom_hotkeys_enabled(false)
                .background_color(tauri::window::Color(0x80, 0x80, 0x80, 0xff));
            app.manage(opts.clone());
            window.build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("cannot start the application");
}
