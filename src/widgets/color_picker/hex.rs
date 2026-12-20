//! Old/new preview chips and the synced hex field.

use super::*;
use crate::model::hex_rgba;

/// Hex text shown in the picker: `#RRGGBB` when opaque, `#RRGGBBAA` otherwise.
pub(super) fn hex_text(color: Rgba) -> String {
    format!("#{}", hex_rgba(color).to_uppercase())
}

/// Draws old/new preview chips and the synced hex field (`#RRGGBB` or `#RRGGBBAA`).
pub(super) fn draw_preview_and_hex(
    ui: &mut egui::Ui,
    mem: &mut ColorPicker,
    color: &mut Rgba,
) -> bool {
    let mut changed = false;
    let stroke = egui::Stroke::new(1.0_f32, ui.visuals().widgets.noninteractive.bg_stroke.color);
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.weak("Old");
            paint_color_chip(ui, mem.original, egui::vec2(96.0, 28.0), stroke);
        });
        ui.vertical(|ui| {
            ui.weak("New");
            paint_color_chip(ui, *color, egui::vec2(96.0, 28.0), stroke);
        });
        ui.vertical(|ui| {
            ui.weak("Hex #RRGGBB[AA]");
            let resp = ui.add(
                egui::TextEdit::singleline(&mut mem.hex)
                    .desired_width(92.0)
                    .char_limit(9)
                    .hint_text("#RRGGBBAA"),
            );
            if resp.changed() {
                changed |= apply_typed_hex(mem, color);
            }
        });
    });
    changed
}

/// Applies the typed hex text to the color. Six digits keep the current
/// opacity; eight digits also set it. Returns true when the text was valid.
pub(super) fn apply_typed_hex(mem: &mut ColorPicker, color: &mut Rgba) -> bool {
    let digits = mem.hex.trim().trim_start_matches('#');
    let parsed = match digits.len() {
        6 => parse_hex_rgba(digits).map(|c| [c[0], c[1], c[2], color[3]]),
        8 => parse_hex_rgba(digits),
        _ => None,
    };
    let Some(rgba) = parsed else { return false };
    *color = rgba;
    let (h, s, v) = rgb_to_hsv(rgb_of(rgba));
    mem.hsv = [h, s, v];
    true
}
