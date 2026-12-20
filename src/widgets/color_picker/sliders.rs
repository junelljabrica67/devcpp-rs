//! RGB/HSV mode switch, color sliders and the opacity slider.

use super::*;

/// Draws the RGB/HSV mode switch, the color sliders and the opacity slider.
pub(super) fn draw_mode_and_sliders(
    ui: &mut egui::Ui,
    mem: &mut ColorPicker,
    color: &mut Rgba,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        if ui.selectable_label(!mem.edit_hsv, "RGB").clicked() {
            mem.edit_hsv = false;
            let (h, s, v) = rgb_to_hsv(rgb_of(*color));
            mem.hsv = [h, s, v];
        }
        if ui.selectable_label(mem.edit_hsv, "HSV").clicked() {
            mem.edit_hsv = true;
            let (h, s, v) = rgb_to_hsv(rgb_of(*color));
            mem.hsv = [h, s, v];
        }
    });
    changed |= if mem.edit_hsv {
        draw_hsv_sliders(ui, mem, color)
    } else {
        draw_rgb_sliders(ui, mem, color)
    };
    changed |= draw_opacity_slider(ui, mem, color);
    changed
}

/// Draws the R, G and B sliders; returns true when a channel changed.
pub(super) fn draw_rgb_sliders(ui: &mut egui::Ui, mem: &mut ColorPicker, color: &mut Rgba) -> bool {
    let before = rgb_of(*color);
    Slider::new("R", 0..=255)
        .width(220.0)
        .show(ui, &mut color[0]);
    Slider::new("G", 0..=255)
        .width(220.0)
        .show(ui, &mut color[1]);
    Slider::new("B", 0..=255)
        .width(220.0)
        .show(ui, &mut color[2]);
    if rgb_of(*color) == before {
        return false;
    }
    let (h, s, v) = rgb_to_hsv(rgb_of(*color));
    mem.hsv = [h, s, v];
    mem.hex = hex_text(*color);
    true
}

/// Draws the H, S and V sliders; returns true when a value changed.
pub(super) fn draw_hsv_sliders(ui: &mut egui::Ui, mem: &mut ColorPicker, color: &mut Rgba) -> bool {
    let mut h = mem.hsv[0];
    let mut s = mem.hsv[1];
    let mut v = mem.hsv[2];
    draw_hsv_slider(ui, "H", &mut h, 0.0..=360.0);
    draw_hsv_slider(ui, "S", &mut s, 0.0..=100.0);
    draw_hsv_slider(ui, "V", &mut v, 0.0..=100.0);
    let moved = (h - mem.hsv[0]).abs() > 1e-4
        || (s - mem.hsv[1]).abs() > 1e-4
        || (v - mem.hsv[2]).abs() > 1e-4;
    if !moved {
        return false;
    }
    mem.hsv = [h, s, v];
    let rgb = hsv_to_rgb(h, s, v);
    color[..3].copy_from_slice(&rgb);
    mem.hex = hex_text(*color);
    true
}

/// Draws the opacity (alpha) slider with a percentage readout.
pub(super) fn draw_opacity_slider(
    ui: &mut egui::Ui,
    mem: &mut ColorPicker,
    color: &mut Rgba,
) -> bool {
    let changed = Slider::new("A", 0..=255)
        .width(220.0)
        .show(ui, &mut color[3]);
    ui.weak(format!(
        "Opacity {}%  (0% = transparent, 100% = solid)",
        opacity_percent(color[3])
    ));
    if changed {
        mem.hex = hex_text(*color);
    }
    changed
}

/// Converts an alpha byte to a rounded percentage.
pub(super) fn opacity_percent(alpha: u8) -> u32 {
    (alpha as f32 / 255.0 * 100.0).round() as u32
}

/// Draws one HSV slider row with a numeric box.
pub(super) fn draw_hsv_slider(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
) {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.spacing_mut().slider_width = 205.0;
        ui.add(egui::Slider::new(value, range.clone()).show_value(false));
        ui.add(egui::DragValue::new(value).range(range).speed(1.0));
    });
}
