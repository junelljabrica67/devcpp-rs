//! Autocomplete tab of the Editor Options dialog.

use crate::settings;
use crate::ui::editor_options::previews::*;
use crate::ui::helpers::*;
use eframe::egui;

/// Draws the Autocomplete tab of Editor Options.
pub(crate) fn editor_autocomplete_tab(ui: &mut egui::Ui, s: &mut settings::Settings) {
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(egui::vec2(470.0, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
            theme_actions(ui, s);
            ui.add_space(4.0);
            group_box(ui, "Behavior", |ui| {
                ui.checkbox(&mut s.theme_config.ac_enabled, "Enable autocomplete popup");
                egui::Grid::new("ac-behavior").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                    ui.label("Trigger after characters:");
                    ui.add(egui::DragValue::new(&mut s.theme_config.ac_min_prefix).range(1..=5));
                    ui.end_row();
                    ui.label("Show delay (ms):");
                    ui.add(egui::DragValue::new(&mut s.theme_config.ac_delay_ms).range(0..=2000).speed(10.0));
                    ui.end_row();
                    ui.label("Maximum visible items:");
                    ui.add(egui::DragValue::new(&mut s.theme_config.ac_max_visible).range(1..=15));
                    ui.end_row();
                    ui.label("Accept with:");
                    egui::ComboBox::from_id_salt("ac-accept")
                        .selected_text(&s.theme_config.ac_accept)
                        .width(130.0)
                        .show_ui(ui, |ui| {
                            for name in ["Tab", "Enter", "Tab or Enter"] {
                                ui.selectable_value(&mut s.theme_config.ac_accept, name.into(), name);
                            }
                        });
                    ui.end_row();
                });
                ui.checkbox(&mut s.theme_config.ac_case_sensitive, "Case-sensitive matching");
            });
            ui.add_space(4.0);
            group_box(ui, "Popup colors", |ui| {
                egui::Grid::new("ac-popup-colors").num_columns(2).spacing([10.0, 3.0]).show(ui, |ui| {
                    color_field_row(ui, "Popup background:", "ac-popup-bg", &mut s.theme_config.ac_popup_bg, &mut s.theme_config.custom_colors);
                    color_field_row(ui, "Popup border:", "ac-popup-border", &mut s.theme_config.ac_popup_border, &mut s.theme_config.custom_colors);
                    color_field_row(ui, "Popup text:", "ac-popup-text", &mut s.theme_config.ac_popup_text, &mut s.theme_config.custom_colors);
                    color_field_row(ui, "Selected item background:", "ac-selected-bg", &mut s.theme_config.ac_selected_bg, &mut s.theme_config.custom_colors);
                    color_field_row(ui, "Selected item text:", "ac-selected-text", &mut s.theme_config.ac_selected_text, &mut s.theme_config.custom_colors);
                    color_field_row(ui, "Matched-character highlight:", "ac-match-highlight", &mut s.theme_config.ac_match_highlight, &mut s.theme_config.custom_colors);
                });
            });
            ui.add_space(4.0);
            group_box(ui, "Item type colors", |ui| {
                egui::Grid::new("ac-item-colors").num_columns(2).spacing([10.0, 3.0]).show(ui, |ui| {
                    color_field_row(ui, "Function:", "ac-color-function", &mut s.theme_config.ac_color_function, &mut s.theme_config.custom_colors);
                    color_field_row(ui, "Variable:", "ac-color-variable", &mut s.theme_config.ac_color_variable, &mut s.theme_config.custom_colors);
                    color_field_row(ui, "Keyword:", "ac-color-keyword", &mut s.theme_config.ac_color_keyword, &mut s.theme_config.custom_colors);
                    color_field_row(ui, "Class / struct:", "ac-color-type", &mut s.theme_config.ac_color_type, &mut s.theme_config.custom_colors);
                    color_field_row(ui, "Macro:", "ac-color-macro", &mut s.theme_config.ac_color_macro, &mut s.theme_config.custom_colors);
                });
            });
            ui.add_space(4.0);
            group_box(ui, "Popup font", |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label("Font family:");
                        font_choice_box(ui, "ac-font", &mut s.theme_config.ac_font_family, 300.0, 60.0);
                    });
                    ui.add_space(16.0);
                    ui.vertical(|ui| {
                        ui.label("Size:");
                        ui.add(egui::DragValue::new(&mut s.theme_config.ac_font_size).range(6.0..=40.0).speed(0.25));
                    });
                });
            });
            ui.add_space(4.0);
            ui.weak("Every color, font and behavior change applies live to the completion popup and the preview.");
        });
        ui.add_space(6.0);
        ui.vertical(|ui| {
            ui.label(egui::RichText::new("Live Autocomplete Preview").strong());
            ui.add_space(2.0);
            completion_preview(ui, s, 350.0, None);
            ui.add_space(4.0);
            ui.weak("Generated from the current autocomplete settings, typed prefix and custom items.");
        });
    });
}

/// Autocomplete tab of the Editor Options dialog.
pub(crate) struct AutocompleteTab;

impl crate::ui::editor_options::SettingsTab for AutocompleteTab {
    fn title(&self) -> &'static str {
        "Autocomplete"
    }
    fn show(
        &self,
        ui: &mut egui::Ui,
        settings: &mut settings::Settings,
        _state: &mut crate::ui::editor_options::TabState,
    ) {
        editor_autocomplete_tab(ui, settings);
    }
}
