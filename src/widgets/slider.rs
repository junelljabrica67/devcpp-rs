//! Reusable labelled slider widget with a visible numeric value box.

use eframe::egui;

/// A labelled slider over a numeric range with a number box beside it.
pub struct Slider {
    label: String,
    range: std::ops::RangeInclusive<u8>,
    width: f32,
}

impl Slider {
    /// Creates a slider for integer values in `range`.
    pub fn new(label: impl Into<String>, range: std::ops::RangeInclusive<u8>) -> Self {
        Slider {
            label: label.into(),
            range,
            width: 230.0,
        }
    }

    /// Sets the slider track width.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Draws the labelled slider and number box, returning true when changed.
    pub fn show(&self, ui: &mut egui::Ui, value: &mut u8) -> bool {
        let old = *value;
        ui.horizontal(|ui| {
            ui.label(&self.label);
            ui.spacing_mut().slider_width = self.width;
            ui.add(egui::Slider::new(value, self.range.clone()).show_value(false));
            ui.add(
                egui::DragValue::new(value)
                    .range(self.range.clone())
                    .speed(1.0),
            );
        });
        *value != old
    }
}
