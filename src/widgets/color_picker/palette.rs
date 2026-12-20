//! The persisted 16-slot custom palette.

use super::sliders::opacity_percent;
use super::*;

/// Draws the two-row 16-slot custom color palette and store button.
pub(super) fn draw_custom_palette(
    ui: &mut egui::Ui,
    mem: &mut ColorPicker,
    color: &mut Rgba,
    palette: &mut [Rgba],
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(format!("Custom colors (slot {}):", mem.slot + 1));
        if ui
            .button("Store current color")
            .on_hover_text("Save the current color, including its opacity, in the selected slot")
            .clicked()
        {
            palette[mem.slot.min(15)] = *color;
        }
    });
    for row in 0..2 {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for col in 0..8 {
                changed |= draw_palette_slot(ui, mem, color, palette, row * 8 + col);
            }
        });
    }
    changed
}

/// Draws one selectable custom color slot and returns true when clicked.
pub(super) fn draw_palette_slot(
    ui: &mut egui::Ui,
    mem: &mut ColorPicker,
    color: &mut Rgba,
    palette: &[Rgba],
    i: usize,
) -> bool {
    let (rect, r) = ui.allocate_exact_size(egui::vec2(41.0, 20.0), egui::Sense::click());
    let slot_color = palette[i];
    paint_color_fill(ui.painter(), rect, slot_color);
    let stroke = if mem.slot == i {
        egui::Stroke::new(2.0_f32, ui.visuals().selection.stroke.color)
    } else {
        egui::Stroke::new(1.0_f32, ui.visuals().widgets.noninteractive.bg_stroke.color)
    };
    ui.painter().rect_stroke(rect, 2.0, stroke);
    let clicked = r.clicked();
    r.on_hover_text(format!(
        "Custom color {}: {} (opacity {}%)",
        i + 1,
        hex_text(slot_color),
        opacity_percent(slot_color[3])
    ));
    if clicked {
        mem.slot = i;
        *color = slot_color;
        mem.hex = hex_text(*color);
        let (h, s, v) = rgb_to_hsv(rgb_of(*color));
        mem.hsv = [h, s, v];
    }
    clicked
}
