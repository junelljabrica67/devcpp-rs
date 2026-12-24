//! Popup colors and the styled text layout of one completion item.

use super::*;

/// Color used for a completion item kind in the popup, from theme settings.
pub fn kind_color(kind: Kind, theme: &crate::settings::ThemeSettings) -> crate::model::Rgba {
    match kind {
        Kind::Function => theme.ac_color_function,
        Kind::Value => theme.ac_color_variable,
        Kind::Keyword | Kind::Directive => theme.ac_color_keyword,
        Kind::Type | Kind::Header => theme.ac_color_type,
        Kind::Macro => theme.ac_color_macro,
    }
}

/// Builds the colored, prefix-highlighted text for one completion row.
pub fn item_layout_job(
    c: &Completion,
    prefix: &str,
    selected: bool,
    font: egui::FontId,
    theme: &crate::settings::ThemeSettings,
) -> egui::text::LayoutJob {
    use egui::text::{LayoutJob, TextFormat};
    let rgb = |v: crate::model::Rgba| egui::Color32::from_rgba_unmultiplied(v[0], v[1], v[2], v[3]);
    let kind = rgb(kind_color(c.kind, theme));
    let selected_text = rgb(theme.ac_selected_text);
    let popup_text = rgb(theme.ac_popup_text);
    let match_color = rgb(theme.ac_match_highlight);
    let base = if selected { selected_text } else { kind };
    let mut job = LayoutJob::default();
    job.append(c.kind.glyph(), 0.0, TextFormat::simple(font.clone(), base));
    job.append("  ", 0.0, TextFormat::simple(font.clone(), popup_text));
    let matched = matched_char_indices(&c.label, prefix, theme.ac_case_sensitive);
    for (i, ch) in c.label.chars().enumerate() {
        let color = if matched.contains(&i) {
            match_color
        } else {
            base
        };
        let mut buf = [0u8; 4];
        job.append(
            ch.encode_utf8(&mut buf),
            0.0,
            TextFormat::simple(font.clone(), color),
        );
    }
    job
}
