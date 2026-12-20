//! The anchored, draggable popup window of the color picker.

use super::hex::draw_preview_and_hex;
use super::palette::draw_custom_palette;
use super::sliders::draw_mode_and_sliders;
use super::*;

/// Centers the popup over the dialog, kept inside the screen.
fn popup_center(dialog: egui::Rect, screen: egui::Rect) -> egui::Pos2 {
    let center = dialog.center();
    egui::pos2(
        center.x.clamp(screen.left(), screen.right()),
        center.y.clamp(screen.top(), screen.bottom()),
    )
}

/// Buttons clicked in the popup this frame.
#[derive(Default)]
struct PopupButtons {
    ok: bool,
    cancel: bool,
    changed: bool,
}

fn draw_popup_body(
    ui: &mut egui::Ui,
    mem: &mut ColorPicker,
    color: &mut Rgba,
    palette: &mut [Rgba],
    out: &mut PopupButtons,
) {
    ui.set_min_width(360.0);
    ui.strong("Color picker (drag to move)");
    ui.add_space(4.0);
    out.changed |= draw_preview_and_hex(ui, mem, color);
    ui.add_space(4.0);
    out.changed |= draw_mode_and_sliders(ui, mem, color);
    ui.add_space(4.0);
    ui.separator();
    out.changed |= draw_custom_palette(ui, mem, color, palette);
    ui.add_space(2.0);
    ui.separator();
    ui.horizontal(|ui| {
        out.ok |= ui.button("OK").clicked();
        out.cancel |= ui.button("Cancel").clicked();
        ui.weak("Changes preview live");
    });
}

/// Logs the popup geometry, but only when it changed since the last log.
fn log_geometry(
    mem: &mut ColorPicker,
    id: &str,
    rect: egui::Rect,
    dialog: egui::Rect,
    screen: egui::Rect,
) {
    let now = [
        rect.left() as i32,
        rect.top() as i32,
        rect.width() as i32,
        rect.height() as i32,
    ];
    if now == mem.logged_rect {
        return;
    }
    mem.logged_rect = now;
    verbose::log(
        "picker-drawn",
        format!(
            "id={id} rect=({:.1},{:.1},{:.1}x{:.1}) dialog=({:.1},{:.1},{:.1}x{:.1}) screen=({:.1}x{:.1})",
            rect.left(),
            rect.top(),
            rect.width(),
            rect.height(),
            dialog.left(),
            dialog.top(),
            dialog.width(),
            dialog.height(),
            screen.width(),
            screen.height(),
        ),
    );
}

/// Draws the anchored popup; returns (OK clicked, Cancel clicked, color changed).
pub(super) fn draw_picker_popup(
    ui: &mut egui::Ui,
    id: &str,
    mem: &mut ColorPicker,
    color: &mut Rgba,
    palette: &mut [Rgba],
    swatch_rect: egui::Rect,
) -> (bool, bool, bool) {
    let mut out = PopupButtons::default();
    let screen = ui.ctx().screen_rect();
    let dialog_rect = ui
        .ctx()
        .memory(|m| m.area_rect(ui.layer_id().id))
        .unwrap_or(screen);
    let mut area = egui::Area::new(egui::Id::new(("devcpp-color-picker", id)))
        .order(egui::Order::Foreground)
        .pivot(egui::Align2::CENTER_CENTER)
        .movable(true)
        .constrain_to(screen);
    if !mem.positioned {
        area = area.current_pos(popup_center(dialog_rect, screen));
    }
    let area_resp = area.show(ui.ctx(), |ui| {
        egui::Frame::popup(ui.style())
            .show(ui, |ui| draw_popup_body(ui, mem, color, palette, &mut out));
    });
    mem.positioned = true;
    let rect = area_resp.response.rect;
    log_geometry(mem, id, rect, dialog_rect, screen);
    let ctx = ui.ctx().clone();
    let escape = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    let clicked_out = ctx.input(|i| {
        i.pointer.any_click()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !rect.contains(p) && !swatch_rect.contains(p))
    });
    if escape || clicked_out {
        out.cancel = true;
    }
    (out.ok, out.cancel, out.changed)
}
