//! Clickable color swatch and painted color chip widgets.

use crate::model::Rgba;
use eframe::egui;

/// Side length of one checkerboard square drawn behind translucent colors.
const CHECKER_CELL: f32 = 6.0;

/// Converts an RGBA color to an egui color (alpha is straight, not premultiplied).
pub fn to_color32(c: Rgba) -> egui::Color32 {
    egui::Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])
}

/// Paints a light/dark checkerboard so transparency is visible.
pub fn paint_checkerboard(painter: &egui::Painter, rect: egui::Rect) {
    let light = egui::Color32::from_gray(205);
    let dark = egui::Color32::from_gray(150);
    painter.rect_filled(rect, 2.0, light);
    let cols = (rect.width() / CHECKER_CELL).ceil() as i32;
    let rows = (rect.height() / CHECKER_CELL).ceil() as i32;
    for row in 0..rows {
        for col in 0..cols {
            if (row + col) % 2 == 0 {
                continue;
            }
            let min = rect.min + egui::vec2(col as f32 * CHECKER_CELL, row as f32 * CHECKER_CELL);
            let cell = egui::Rect::from_min_size(min, egui::vec2(CHECKER_CELL, CHECKER_CELL));
            painter.rect_filled(cell.intersect(rect), 0.0, dark);
        }
    }
}

/// Paints a color over a checkerboard when it is not fully opaque.
pub fn paint_color_fill(painter: &egui::Painter, rect: egui::Rect, color: Rgba) {
    if color[3] < 255 {
        paint_checkerboard(painter, rect);
    }
    painter.rect_filled(rect, 2.0, to_color32(color));
}

/// A rectangular color swatch used to open the color picker.
pub struct ColorSwatch {
    size: egui::Vec2,
}

impl Default for ColorSwatch {
    fn default() -> Self {
        ColorSwatch {
            size: egui::vec2(30.0, 20.0),
        }
    }
}

impl ColorSwatch {
    /// Draws the swatch, highlighting it while its picker is open.
    pub fn show(
        &self,
        ui: &mut egui::Ui,
        color: Rgba,
        active: bool,
    ) -> (egui::Response, egui::Rect) {
        let (rect, resp) = ui.allocate_exact_size(self.size, egui::Sense::click());
        paint_color_fill(ui.painter(), rect, color);
        let stroke = if active {
            egui::Stroke::new(2.0_f32, ui.visuals().selection.stroke.color)
        } else {
            egui::Stroke::new(1.0_f32, ui.visuals().widgets.noninteractive.bg_stroke.color)
        };
        ui.painter().rect_stroke(rect, 2.0, stroke);
        (resp.on_hover_text("Click to open the color picker"), rect)
    }
}

/// Paints a read-only color chip with a border.
pub fn paint_color_chip(
    ui: &mut egui::Ui,
    color: Rgba,
    size: egui::Vec2,
    stroke: egui::Stroke,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::hover());
    paint_color_fill(ui.painter(), rect, color);
    ui.painter().rect_stroke(rect, 2.0, stroke);
    resp
}
