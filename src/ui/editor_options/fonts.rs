//! Fonts tab of the Editor Options dialog.

use crate::highlight::{self};
use crate::settings;
use crate::ui::editor_options::previews::*;
use crate::ui::helpers::*;
use eframe::egui;

/// Draws the Fonts tab of Editor Options.
pub(crate) fn editor_fonts_tab(ui: &mut egui::Ui, s: &mut settings::Settings) {
    let before = (s.editor_font.clone(), s.gutter_font.clone());
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(470.0, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                group_box(ui, "Editor", |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label("Font:");
                            font_choice_box(ui, "editor-font", &mut s.editor_font, 300.0, 60.0);
                        });
                        ui.add_space(20.0);
                        ui.vertical(|ui| {
                            ui.label("Size:");
                            ui.add(
                                egui::DragValue::new(&mut s.font_size)
                                    .range(6.0..=40.0)
                                    .speed(0.25),
                            );
                        });
                    });
                });
                ui.add_space(4.0);
                group_box(ui, "Gutter", |ui| {
                    ui.columns(3, |cols| {
                        cols[0].checkbox(&mut s.gutter_visible, "Visible");
                        cols[0].checkbox(&mut s.gutter_auto_size, "Auto size");
                        cols[0].checkbox(&mut s.gutter_custom_font, "Use custom font");
                        cols[1].checkbox(&mut s.gutter_line_numbers, "Line numbers");
                        cols[1].checkbox(&mut s.gutter_start_zero, "Start at zero");
                        cols[1].checkbox(&mut s.gutter_leading_zeros, "Show leading zeros");
                        cols[2].horizontal(|ui| {
                            ui.label("Gutter width:");
                            ui.add(egui::DragValue::new(&mut s.gutter_width).range(1..=9));
                        });
                    });
                    ui.add_space(2.0);
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label("Font:");
                            font_choice_box(ui, "gutter-font", &mut s.gutter_font, 300.0, 50.0);
                        });
                        ui.add_space(20.0);
                        ui.vertical(|ui| {
                            ui.label("Size:");
                            ui.add(
                                egui::DragValue::new(&mut s.gutter_font_size)
                                    .range(6.0..=40.0)
                                    .speed(0.25),
                            );
                        });
                    });
                });
                ui.add_space(6.0);
                ui.weak("Hint: use Ctrl+Scroll in the editor to change text size");
            },
        );
        ui.add_space(6.0);
        ui.vertical(|ui| {
            ui.label(egui::RichText::new("Live Preview").strong());
            ui.add_space(2.0);
            let _ = live_editor_preview(ui, s, 340.0, false);
            ui.add_space(4.0);
            ui.weak("The editor and gutter fonts and sizes are applied live.");
        });
    });
    if before.0 != s.editor_font || before.1 != s.gutter_font {
        highlight::install_fonts(ui.ctx(), &s.editor_font, &s.gutter_font);
    }
}

/// Fonts tab of the Editor Options dialog.
pub(crate) struct FontsTab;

impl crate::ui::editor_options::SettingsTab for FontsTab {
    fn title(&self) -> &'static str {
        "Fonts"
    }
    fn show(
        &self,
        ui: &mut egui::Ui,
        settings: &mut settings::Settings,
        _state: &mut crate::ui::editor_options::TabState,
    ) {
        editor_fonts_tab(ui, settings);
    }
}
