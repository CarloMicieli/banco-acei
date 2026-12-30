//! Command line (see "Application contract" in spike/shared/README.md).

use serde::Serialize;
use tauri::Monitor;

pub const USAGE: &str =
    "usage: acei-tauri [--size WxH] [--fullscreen] [--scenario 1|2|3] [--bench FILE]
                  [--renderer canvas|svg] [--display-scale N]";

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Options {
    /// Window content size in physical pixels.
    pub size: (u32, u32),
    pub fullscreen: bool,
    pub scenario: u32,
    pub bench: Option<String>,
    pub renderer: String,
    /// Real scale of the display (for example 1.25); 0 until detected.
    pub display_scale: f64,
    /// Scale the window is drawn at, a whole number in GTK 3.
    pub buffer_scale: f64,
    pub started_unix_ms: f64,
}

impl Options {
    pub fn parse(
        mut args: impl Iterator<Item = String>,
        started_unix_ms: f64,
    ) -> Result<Self, String> {
        let mut o = Self {
            size: (1920, 1080),
            fullscreen: false,
            scenario: 1,
            bench: None,
            renderer: "canvas".into(),
            display_scale: 0.0,
            buffer_scale: 1.0,
            started_unix_ms,
        };
        while let Some(arg) = args.next() {
            let mut value = || args.next().ok_or(format!("{arg} needs a value"));
            match arg.as_str() {
                "--fullscreen" => o.fullscreen = true,
                "--bench" => o.bench = Some(value()?),
                "--size" => o.size = parse_size(&value()?).ok_or("--size needs WxH")?,
                "--scenario" => {
                    o.scenario = value()?
                        .parse()
                        .ok()
                        .filter(|n| (1..=3).contains(n))
                        .ok_or("--scenario needs 1, 2 or 3")?;
                }
                "--renderer" => {
                    o.renderer = value()?;
                    if !["canvas", "svg"].contains(&o.renderer.as_str()) {
                        return Err("--renderer needs canvas or svg".into());
                    }
                }
                "--display-scale" => {
                    o.display_scale = value()?
                        .parse()
                        .ok()
                        .filter(|s| (0.5..=8.0).contains(s))
                        .ok_or("--display-scale needs a number")?;
                }
                _ => return Err(format!("unknown argument: {arg}")),
            }
        }
        Ok(o)
    }
}

fn parse_size(text: &str) -> Option<(u32, u32)> {
    let (w, h) = text.split_once('x')?;
    let (w, h) = (w.parse().ok()?, h.parse().ok()?);
    (w > 0 && h > 0).then_some((w, h))
}

/// GTK 3 only knows whole scale factors: at 125 % it reports 2 and lets the compositor shrink the
/// picture. The real scale is the panel's pixel width divided by the monitor's logical width.
/// The pixel width comes from the kernel's list of display modes (the preferred one is first).
pub fn detect_display_scale(monitor: &Monitor) -> f64 {
    let reported = monitor.scale_factor();
    let (width, height) = (
        f64::from(monitor.size().width) / reported,
        f64::from(monitor.size().height) / reported,
    );
    let modes = std::fs::read_dir("/sys/class/drm").into_iter().flatten();
    modes
        .flatten()
        .filter_map(|card| std::fs::read_to_string(card.path().join("modes")).ok())
        .filter_map(|modes| parse_size(modes.lines().next()?))
        .map(|(w, h)| (f64::from(w) / width, f64::from(h) / height))
        .find(|(x, y)| (x - y).abs() < 0.01 && *x > reported - 1.0 && *x <= reported)
        .map_or(reported, |(x, _)| x)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Options, String> {
        Options::parse(args.iter().map(ToString::to_string), 0.0)
    }

    #[test]
    fn reads_all_options() {
        let o = parse(&[
            "--size",
            "3840x2160",
            "--scenario",
            "3",
            "--bench",
            "out.json",
        ])
        .unwrap();
        assert_eq!(o.size, (3840, 2160));
        assert_eq!(o.scenario, 3);
        assert_eq!(o.bench.as_deref(), Some("out.json"));
    }

    #[test]
    fn rejects_bad_values() {
        for args in [
            &["--size", "0x5"][..],
            &["--scenario", "4"],
            &["--bench"],
            &["--what"],
        ] {
            assert!(parse(args).is_err(), "{args:?}");
        }
    }
}
