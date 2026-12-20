//! Tabs tab of the Editor Options dialog.

use crate::settings;
use crate::ui::editor_options::previews::*;
use crate::ui::helpers::*;
use eframe::egui;

/// Draws the Tabs tab of Editor Options.
pub(crate) fn editor_tabs_theme_tab(ui: &mut egui::Ui, s: &mut settings::Settings) {
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(egui::vec2(470.0, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
            theme_actions(ui, s);
            ui.add_space(4.0);
            group_box(ui, "Tab bar colors", |ui| {
                egui::Grid::new("tab-colors").num_columns(2).spacing([10.0, 3.0]).show(ui, |ui| {
                    color_field_row(ui, "Tab-bar background:", "tab-bar-bg", &mut s.theme_config.tab_bar_bg, &mut s.theme_config.custom_colors);
                    color_field_row(ui, "Active tab background:", "tab-active-bg", &mut s.theme_config.tab_active_bg, &mut s.theme_config.custom_colors);
                    color_field_row(ui, "Active tab text:", "tab-active-fg", &mut s.theme_config.tab_active_fg, &mut s.theme_config.custom_colors);
                    color_field_row(ui, "Active tab indicator:", "tab-indicator", &mut s.theme_config.tab_indicator, &mut s.theme_config.custom_colors);
                    color_field_row(ui, "Inactive tab background:", "tab-inactive-bg", &mut s.theme_config.tab_inactive_bg, &mut s.theme_config.custom_colors);
                    color_field_row(ui, "Inactive tab text:", "tab-inactive-fg", &mut s.theme_config.tab_inactive_fg, &mut s.theme_config.custom_colors);
                    color_field_row(ui, "Tab hover background:", "tab-hover-bg", &mut s.theme_config.tab_hover_bg, &mut s.theme_config.custom_colors);
                    color_field_row(ui, "Modified indicator:", "tab-modified", &mut s.theme_config.tab_modified, &mut s.theme_config.custom_colors);
                    color_field_row(ui, "Close button:", "tab-close", &mut s.theme_config.tab_close, &mut s.theme_config.custom_colors);
                    color_field_row(ui, "Close button hover:", "tab-close-hover", &mut s.theme_config.tab_close_hover, &mut s.theme_config.custom_colors);
                });
            });
            ui.add_space(4.0);
            group_box(ui, "Layout", |ui| {
                egui::Grid::new("tab-layout").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                    ui.label("Indicator position:");
                    egui::ComboBox::from_id_salt("tab-indicator-pos")
                        .selected_text(&s.theme_config.tab_indicator_pos)
                        .width(110.0)
                        .show_ui(ui, |ui| {
                            for name in ["Top", "Bottom"] {
                                ui.selectable_value(&mut s.theme_config.tab_indicator_pos, name.into(), name);
                            }
                        });
                    ui.end_row();
                    ui.label("Indicator thickness (px):");
                    ui.add(egui::Slider::new(&mut s.theme_config.tab_indicator_thickness, 1..=6).show_value(true));
                    ui.end_row();
                });
                ui.checkbox(&mut s.theme_config.tab_show_close, "Show close button");
            });
            ui.add_space(4.0);
            ui.weak("Colors and layout apply live to the editor tab bar.");
        });
        ui.add_space(6.0);
        ui.vertical(|ui| {
            ui.label(egui::RichText::new("Live Tab Bar Preview").strong());
            ui.add_space(2.0);
            paint_tabs_preview(ui, &s.theme_config, 350.0);
            ui.add_space(4.0);
            ui.weak("Shows inactive, active (with modified indicator and indicator bar) and hovered tabs.");
        });
    });
}

/// Tabs tab of the Editor Options dialog.
pub(crate) struct TabsTab;

impl crate::ui::editor_options::SettingsTab for TabsTab {
    fn title(&self) -> &'static str {
        "Tabs"
    }
    fn show(
        &self,
        ui: &mut egui::Ui,
        settings: &mut settings::Settings,
        _state: &mut crate::ui::editor_options::TabState,
    ) {
        editor_tabs_theme_tab(ui, settings);
    }
}
