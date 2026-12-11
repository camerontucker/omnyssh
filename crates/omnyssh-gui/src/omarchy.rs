use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;
use std::time::Duration;

use serde::Serialize;
use tauri::{plugin::TauriPlugin, Manager, Runtime};

#[derive(Clone, Debug, PartialEq, Serialize)]
struct Palette {
    mode: &'static str,
    colors: BTreeMap<&'static str, String>,
}

const COLORS: &[&str] = &[
    "background",
    "foreground",
    "accent",
    "selection",
    "muted",
    "dark_background",
    "lighter_background",
    "light_foreground",
    "bright_foreground",
    "color0",
    "color1",
    "color2",
    "color3",
    "color4",
    "color5",
    "color6",
    "color7",
    "color8",
    "color9",
    "color10",
    "color11",
    "color12",
    "color13",
    "color14",
    "color15",
    "red",
    "green",
    "yellow",
    "blue",
    "magenta",
    "cyan",
    "bright_red",
    "bright_green",
    "bright_yellow",
    "bright_blue",
    "bright_magenta",
    "bright_cyan",
];

fn parse(input: &str) -> Option<Palette> {
    let raw: toml::Table = toml::from_str(input).ok()?;
    let colors: BTreeMap<_, _> = COLORS
        .iter()
        .filter_map(|&key| {
            let value = raw.get(key)?.as_str()?.strip_prefix('#')?;
            (value.len() == 6 && value.bytes().all(|byte| byte.is_ascii_hexdigit()))
                .then(|| (key, format!("#{value}")))
        })
        .collect();
    let bg = colors.get("background")?;
    colors.get("foreground")?;
    let mode = match raw.get("mode").and_then(toml::Value::as_str) {
        Some("light") => "light",
        Some("dark") => "dark",
        _ => {
            let rgb = u32::from_str_radix(&bg[1..], 16).ok()?;
            if 299 * (rgb >> 16) + 587 * ((rgb >> 8) & 255) + 114 * (rgb & 255) > 128_000 {
                "light"
            } else {
                "dark"
            }
        }
    };
    Some(Palette { mode, colors })
}

fn read_palette(home: &Path) -> Option<Palette> {
    for relative in [
        ".local/state/omarchy/current/theme/colors.toml",
        ".config/omarchy/current/theme/colors.toml",
    ] {
        if let Ok(file) = std::fs::File::open(home.join(relative)) {
            let mut input = String::new();
            if file.take(32 * 1024 + 1).read_to_string(&mut input).is_ok()
                && input.len() <= 32 * 1024
            {
                return parse(&input);
            }
        }
    }
    None
}

fn script(palette: &Palette) -> Option<String> {
    let data = serde_json::to_string(palette).ok()?;
    Some(format!(
        "window.__omnyOmarchy = {data}; window.dispatchEvent(new Event('omny-omarchy-theme'));"
    ))
}

pub fn theme_plugin<R: Runtime>() -> TauriPlugin<R> {
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
    let palette = home.as_deref().and_then(read_palette);
    let mut plugin = tauri::plugin::Builder::new("omarchy-theme");
    if let Some(initial) = palette.as_ref().and_then(script) {
        plugin = plugin.js_init_script(initial);
    }
    plugin
        .setup(move |app, _| {
            let Some(home) = home else { return Ok(()) };
            let mut previous = palette;
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                loop {
                    tokio::time::sleep(Duration::from_secs(2)).await;
                    let Some(next) = read_palette(&home) else {
                        continue;
                    };
                    if previous.as_ref() == Some(&next) {
                        continue;
                    }
                    let Some((window, code)) = app.get_webview_window("main").zip(script(&next))
                    else {
                        continue;
                    };
                    if window.eval(&code).is_ok() {
                        previous = Some(next);
                    }
                }
            });
            Ok(())
        })
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_colors_and_does_not_forward_unrelated_toml() {
        let palette = parse(
            r##"
background = "#000000"
foreground = "#AaBbCc"
accent = "#invalid"
color1 = "#123456"
extra = "data not for the webview"
"##,
        )
        .unwrap();
        assert_eq!(palette.mode, "dark");
        assert_eq!(
            palette.colors,
            BTreeMap::from([
                ("background", "#000000".into()),
                ("foreground", "#AaBbCc".into()),
                ("color1", "#123456".into()),
            ])
        );
        assert!(parse("background = \"#000000\"").is_none());
    }

    #[test]
    fn infers_light_for_legacy_palettes() {
        assert_eq!(
            parse(
                r##"
background = "#eeeeee"
foreground = "#222222"
"##
            )
            .unwrap()
            .mode,
            "light"
        );
    }
}
