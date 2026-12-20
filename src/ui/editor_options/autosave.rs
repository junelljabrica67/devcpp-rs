//! Autosave tab of the Editor Options dialog.

use crate::editops;
use crate::settings;
use crate::ui::editor_options::previews::*;
use crate::ui::helpers::*;
use eframe::egui;

/// Draws the Autosave tab of Editor Options.
pub(crate) fn editor_autosave_tab(ui: &mut egui::Ui, s: &mut settings::Settings) {
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(470.0, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.checkbox(&mut s.autosave_enabled, "Enable editor autosave");
                ui.add_space(4.0);
                group_box(ui, "Options", |ui| {
                    ui.add_enabled_ui(s.autosave_enabled, |ui| {
                        let interval = s.autosave_interval;
                        ui.horizontal(|ui| {
                            ui.label(format!("Interval: {interval} minutes"));
                            ui.add_space(30.0);
                            ui.add(
                                egui::Slider::new(&mut s.autosave_interval, 1..=60)
                                    .show_value(false),
                            );
                        });
                    });
                });
                ui.add_space(4.0);
                group_box(ui, "Files", |ui| {
                    ui.add_enabled_ui(s.autosave_enabled, |ui| {
                        ui.radio_value(
                            &mut s.autosave_files,
                            0,
                            "Save only the currently visible file",
                        );
                        ui.radio_value(
                            &mut s.autosave_files,
                            1,
                            "Save all open files after each interval",
                        );
                        ui.radio_value(&mut s.autosave_files, 2, "Save all project files");
                    });
                });
                ui.add_space(4.0);
                group_box(ui, "Filenames", |ui| {
                    ui.add_enabled_ui(s.autosave_enabled, |ui| {
                        ui.radio_value(&mut s.autosave_naming, 0, "Overwrite file");
                        ui.radio_value(&mut s.autosave_naming, 1, "Append UNIX timestamp");
                        ui.radio_value(&mut s.autosave_naming, 2, "Append formatted timestamp");
                    });
                });
                let (unix, formatted) = editops::timestamps_now();
                let example =
                    editops::autosave_name("main.cpp", s.autosave_naming, unix, &formatted);
                ui.add_enabled_ui(s.autosave_enabled, |ui| {
                    ui.label(egui::RichText::new(format!("Example filename: {example}")).weak());
                });
            },
        );
        ui.add_space(6.0);
        ui.vertical(|ui| {
            ui.label(egui::RichText::new("Live Preview").strong());
            ui.add_space(2.0);
            let _ = live_editor_preview(ui, s, 340.0, false);
            ui.add_space(4.0);
            ui.weak("Editor appearance preview, updated live from the current settings.");
        });
    });
}

/// Autosave tab of the Editor Options dialog.
pub(crate) struct AutosaveTab;

impl crate::ui::editor_options::SettingsTab for AutosaveTab {
    fn title(&self) -> &'static str {
        "Autosave"
    }
    fn show(
        &self,
        ui: &mut egui::Ui,
        settings: &mut settings::Settings,
        _state: &mut crate::ui::editor_options::TabState,
    ) {
        editor_autosave_tab(ui, settings);
    }
}
