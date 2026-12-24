//! File-level theme operations for the UI (no raw file I/O in UI code).

use crate::model::Theme;
use std::path::Path;

/// Writes the complete theme JSON document to `path`.
pub fn save_theme_to_disk(path: &Path, theme: &Theme) -> Result<(), String> {
    std::fs::write(path, theme.to_json()).map_err(|e| e.to_string())
}

/// Reads and validates a theme JSON document from `path`.
pub fn load_theme_from_disk(path: &Path) -> Result<Theme, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    Theme::from_json(&text).ok_or_else(|| "not a valid Dev-C++ theme JSON file".to_string())
}
