//! Shared live preview painting for the Editor Options tabs.

use crate::completion;
use crate::highlight::{self, Palette};
use crate::model::*;
use crate::settings;
use eframe::egui::{self};

pub(crate) const LIVE_SAMPLE: &[&str] = &[
    "#include <iostream>",
    "// literals: hex, octal, float, char",
    "int main() {",
    "    int total = 0x1F + 010 + 42; // sum",
    "    float ratio = 1.5f;",
    "    char grade = 'A';",
    "    std::string msg = \"total: \";",
    "    for (int i = 0; i < 10; ++i) {",
    "        total += i;",
    "    }",
    "    int xor = total;",
    "    int résumé = 42;",
    "    std::cout << msg << total << ratio;",
    "    return total;",
    "}",
];

/// Data structure for PreviewMetrics.
#[allow(dead_code)]
pub(crate) struct PreviewMetrics {
    pub(crate) rect: egui::Rect,
    pub(crate) text_x: f32,
    pub(crate) content_top: f32,
    pub(crate) row_h: f32,
    pub(crate) char_w: f32,
    pub(crate) font_size: f32,
    pub(crate) clicked: Option<egui::Pos2>,
}

/// Returns the clamped font size used by previews.
pub(crate) fn preview_font_size(s: &settings::Settings) -> f32 {
    s.font_size.clamp(8.0, 20.0)
}

/// Computes the height of a multi-line editor preview.
pub(crate) fn preview_rows_height(ui: &egui::Ui, s: &settings::Settings, rows: usize) -> f32 {
    let font = highlight::editor_font(preview_font_size(s));
    let row_h = ui
        .fonts(|f| f.row_height(&font))
        .max(preview_font_size(s) + 2.0);
    row_h * rows as f32 + 12.0
}

/// Draws and returns metrics for a live editor preview.
pub(crate) fn live_editor_preview(
    ui: &mut egui::Ui,
    s: &settings::Settings,
    width: f32,
    force_chrome: bool,
) -> PreviewMetrics {
    let height = preview_rows_height(ui, s, LIVE_SAMPLE.len());
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
    let mut metrics = paint_editor_preview(ui, rect, s, LIVE_SAMPLE, force_chrome, None);
    if resp.clicked() {
        metrics.clicked = resp.interact_pointer_pos();
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    metrics
}

/// Draws the Colors tab preview and returns the clicked color element index.
pub(crate) fn colors_preview(
    ui: &mut egui::Ui,
    s: &settings::Settings,
    width: f32,
) -> Option<usize> {
    // The Colors tab always shows every chrome element so its color can be
    // previewed even when the corresponding display toggle is off.
    let metrics = live_editor_preview(ui, s, width, true);
    let pos = metrics.clicked?;
    let name = clicked_element_name(&metrics, pos);
    COLOR_ELEMENTS.iter().position(|n| *n == name)
}

mod click;
mod code_preview;
mod completion_preview;
mod editor_preview;
mod tabs_preview;
#[cfg(test)]
mod tests;

use click::clicked_element_name;

/// Foldable sample blocks in [`LIVE_SAMPLE`], as (opening row, closing row).
pub(crate) const PREVIEW_FOLDS: &[(usize, usize)] = &[(2, 14), (7, 9)];

/// Gutter x coordinate of the sample fold chevrons and guides.
pub(crate) fn preview_fold_x(text_x: f32) -> f32 {
    text_x - 16.0
}

pub(crate) use code_preview::code_preview;
pub(crate) use completion_preview::{accept_hint, completion_preview};
pub(crate) use editor_preview::paint_editor_preview;
pub(crate) use tabs_preview::paint_tabs_preview;
