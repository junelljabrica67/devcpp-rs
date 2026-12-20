//! Loading and saving `EditorSettings` to `~/.config/devcpp-rs/settings`.

use crate::model::*;
use std::path::PathBuf;

/// Returns the per-user configuration directory for the app.
pub fn config_dir() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".config")))?;
    Some(base.join("devcpp-rs"))
}

fn file() -> Option<PathBuf> {
    Some(config_dir()?.join("settings"))
}

/// Path of the single JSON file holding all v8 theme/customization settings.
pub fn theme_file() -> Option<PathBuf> {
    Some(config_dir()?.join("theme.json"))
}

fn default_user_dir() -> String {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    let docs = home.join("Documents");
    if docs.is_dir() {
        docs.display().to_string()
    } else {
        home.display().to_string()
    }
}

fn oneline(s: &str) -> String {
    s.replace('\r', "").replace('\n', ";")
}

fn multiline(s: &str) -> String {
    s.replace(';', "\n")
}

/// Escapes newlines and backslashes so multi-line text can live on one settings line.
fn encode(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => {}
            _ => out.push(c),
        }
    }
    out
}

fn decode(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn hex(color: Rgba) -> String {
    hex_rgba(color)
}

fn truth(v: &str, default: bool) -> bool {
    match v {
        "true" | "1" | "yes" => true,
        "false" | "0" | "no" => false,
        _ => default,
    }
}

fn bool_line(out: &mut String, key: &str, value: bool) {
    out.push_str(&format!("{key}={value}\n"));
}

fn parse_rect(value: &str) -> Option<[f32; 4]> {
    let mut parts = value.split(',').map(|p| p.trim().parse::<f32>().ok());
    let rect = [
        parts.next()??,
        parts.next()??,
        parts.next()??,
        parts.next()??,
    ];
    if parts.next().is_some() {
        return None;
    }
    Some(rect)
}

fn format_rect(rect: [f32; 4]) -> String {
    format!("{},{},{},{}", rect[0], rect[1], rect[2], rect[3])
}

mod defaults;
mod entries;
mod keys;
mod parse;
#[cfg(test)]
mod tests;
mod write;

impl EditorSettings {
    /// Loads a Dev-C++ project file from disk.
    pub fn load() -> EditorSettings {
        Settings::load_from(file().as_deref())
    }

    /// Loads settings from an optional settings file path.
    pub fn load_from(path: Option<&std::path::Path>) -> EditorSettings {
        let mut s = Settings::defaults();
        let text = path
            .and_then(|f| std::fs::read_to_string(f).ok())
            .unwrap_or_default();
        let entries = parse::collect(&text, &mut s);
        entries.apply(&mut s);
        load_theme_file(&mut s, path);
        s.theme_config.normalize();
        s.active_set = s.active_set.min(s.compiler_sets.len().saturating_sub(1));
        s.recent.truncate(s.recent_limit.max(1) as usize);
        s
    }

    /// Deletes the persisted settings and theme files.
    pub fn remove_file() -> std::io::Result<()> {
        if let Some(f) = file() {
            if f.exists() {
                std::fs::remove_file(&f)?;
            }
            if let Some(theme) = theme_file() {
                if theme.exists() {
                    std::fs::remove_file(theme)?;
                }
            }
        }
        Ok(())
    }

    /// Saves the project to its current path.
    pub fn save(&self) -> std::io::Result<()> {
        match file() {
            Some(f) => self.save_to(&f),
            None => Ok(()),
        }
    }

    /// Persists settings and theme JSON beside the given path.
    pub fn save_to(&self, f: &std::path::Path) -> std::io::Result<()> {
        if let Some(dir) = f.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let mut text = self.basics_text();
        self.write_editing(&mut text);
        self.write_fonts(&mut text);
        self.write_colors(&mut text);
        self.write_snippets(&mut text);
        self.write_completion(&mut text);
        self.write_autosave(&mut text);
        self.write_environment(&mut text);
        self.write_layout(&mut text);
        self.write_directories(&mut text);
        self.write_programs(&mut text);
        std::fs::write(f, text)?;
        let theme_path = f.with_file_name("theme.json");
        std::fs::write(theme_path, self.theme_config.to_json())
    }
}

/// Reads `theme.json` beside the settings file, or derives the theme
/// from the legacy completion keys when it is missing or invalid.
fn load_theme_file(s: &mut Settings, path: Option<&std::path::Path>) {
    let mut theme_loaded = false;
    if let Some(tp) = path.map(|p| p.with_file_name("theme.json")) {
        if let Ok(text) = std::fs::read_to_string(tp) {
            if let Some(theme) = ThemeSettings::from_json(&text) {
                s.theme_config = theme;
                theme_loaded = true;
            }
        }
    }
    if !theme_loaded {
        s.theme_config.ac_enabled = s.symbol_completion;
        s.theme_config.ac_min_prefix = s.completion_min_prefix.clamp(1, 5);
    }
}
