//! Reusable custom color picker popup with live preview, RGB/HSV sliders,
//! an opacity (alpha) slider, numeric boxes, synced hex input and a persisted
//! 16-slot custom palette.
//!
//! [`color_combo`] is the entry point: a swatch that opens the popup drawn
//! by [`popup`]. The popup's parts live in [`hex`], [`sliders`] and
//! [`palette`].

mod hex;
mod palette;
mod popup;
mod sliders;
#[cfg(test)]
mod tests;

use crate::app::verbose;
use crate::model::{hsv_to_rgb, parse_hex_rgba, rgb_of, rgb_to_hsv, Rgba};
use crate::widgets::color_swatch::{paint_color_chip, paint_color_fill, ColorSwatch};
use crate::widgets::slider::Slider;
use eframe::egui;

use hex::hex_text;

/// Popup state for the reusable custom color picker.
#[derive(Clone)]
pub struct ColorPicker {
    open: Option<String>,
    positioned: bool,
    original: Rgba,
    hex: String,
    hsv: [f32; 3],
    edit_hsv: bool,
    slot: usize,
    /// Last popup rectangle written to the verbose log (to log changes only).
    logged_rect: [i32; 4],
}

impl Default for ColorPicker {
    fn default() -> Self {
        ColorPicker {
            open: None,
            positioned: false,
            original: [0, 0, 0, 255],
            hex: "#000000".into(),
            hsv: [0.0; 3],
            edit_hsv: false,
            slot: 0,
            logged_rect: [0; 4],
        }
    }
}

fn picker_mem_id() -> egui::Id {
    egui::Id::new("devcpp-color-picker-memory")
}

fn open_picker(mem: &mut ColorPicker, id: &str, color: Rgba) {
    verbose::log("picker-open-requested", format!("id={id} rgba={color:?}"));
    mem.open = Some(id.to_string());
    mem.positioned = false;
    mem.original = color;
    mem.hex = hex_text(color);
    let (h, s, v) = rgb_to_hsv(rgb_of(color));
    mem.hsv = [h, s, v];
    mem.edit_hsv = false;
    mem.slot = 0;
}

/// Resets all picker popup state (called when dialogs close).
pub fn reset_color_pickers(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(picker_mem_id(), ColorPicker::default()));
}

/// Pads or trims the palette to exactly 16 slots.
fn normalize_palette(palette: &mut Vec<Rgba>) {
    while palette.len() < 16 {
        palette.push([0x40, 0x48, 0x50, 0xff]);
    }
    palette.truncate(16);
}

/// Draws the swatch and its custom picker popup. The passed color is updated
/// live while the popup is open; Cancel restores the color from before opening.
pub fn color_combo(ui: &mut egui::Ui, id: &str, color: &mut Rgba, palette: &mut Vec<Rgba>) -> bool {
    normalize_palette(palette);
    let start_color = *color;
    let mut mem: ColorPicker = ui
        .ctx()
        .data(|d| d.get_temp(picker_mem_id()).unwrap_or_default());
    let (swatch_resp, swatch_rect) =
        ColorSwatch::default().show(ui, *color, mem.open.as_deref() == Some(id));
    if swatch_resp.clicked() {
        verbose::log(
            "swatch-clicked",
            format!("id={id} current_open={:?}", mem.open),
        );
        if mem.open.as_deref() == Some(id) {
            *color = mem.original;
            mem.open = None;
        } else {
            open_picker(&mut mem, id, *color);
        }
    }
    let mut changed_now = *color != start_color;
    if mem.open.as_deref() == Some(id) {
        changed_now |= run_popup(ui, id, &mut mem, color, palette, swatch_rect);
    }
    if changed_now {
        verbose::log("color-applied", format!("id={id} rgba={:?}", *color));
    }
    ui.ctx().data_mut(|d| d.insert_temp(picker_mem_id(), mem));
    changed_now
}

/// Draws the open popup and applies OK / Cancel; returns whether the color changed.
fn run_popup(
    ui: &mut egui::Ui,
    id: &str,
    mem: &mut ColorPicker,
    color: &mut Rgba,
    palette: &mut [Rgba],
    swatch_rect: egui::Rect,
) -> bool {
    let (ok, cancel, changed) = popup::draw_picker_popup(ui, id, mem, color, palette, swatch_rect);
    let mut changed_now = changed;
    if changed {
        verbose::log("color-chosen", format!("id={id} rgba={:?}", *color));
    }
    if ok {
        verbose::log("picker-ok", format!("id={id} rgba={:?}", *color));
        mem.open = None;
    } else if cancel {
        verbose::log(
            "picker-cancel",
            format!("id={id} restoring={:?}", mem.original),
        );
        *color = mem.original;
        changed_now = true;
        mem.open = None;
    }
    changed_now
}
