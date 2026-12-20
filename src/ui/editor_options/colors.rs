//! Colors tab of the Editor Options dialog.

use crate::app::verbose;
use crate::model::*;
use crate::settings;
use crate::ui::editor_options::previews::*;
use crate::ui::helpers::*;
use crate::widgets::color_picker::color_combo;
use eframe::egui;

/// Ensures the settings contain every canonical color element in order.
fn ensure_color_elements(s: &mut settings::Settings) {
    if s.colors.len() == COLOR_ELEMENTS.len()
        && COLOR_ELEMENTS
            .iter()
            .all(|name| s.colors.iter().any(|c| c.name == *name))
    {
        return;
    }
    let defaults = settings::default_colors(s.dark_editor);
    let existing = std::mem::take(&mut s.colors);
    s.colors = COLOR_ELEMENTS
        .iter()
        .map(|name| {
            existing
                .iter()
                .find(|c| c.name == *name)
                .cloned()
                .or_else(|| defaults.iter().find(|c| c.name == *name).cloned())
                .unwrap_or_else(|| ElementColor::new(name, [0, 0, 0], [0x2a, 0x30, 0x33]))
        })
        .collect();
}

/// Draws the Colors tab of Editor Options.
pub(crate) fn editor_colors_tab(
    ui: &mut egui::Ui,
    s: &mut settings::Settings,
    selection: &mut usize,
) {
    ensure_color_elements(s);
    *selection = (*selection).min(COLOR_ELEMENTS.len().saturating_sub(1));
    ui.horizontal_top(|ui| {
        draw_element_column(ui, s, selection);
        draw_preview_column(ui, s, selection);
    });
    ui.add_space(8.0);
    draw_theme_row(ui, s);
}

/// Draws the element list, selected element swatches and style checkboxes.
fn draw_element_column(ui: &mut egui::Ui, s: &mut settings::Settings, selection: &mut usize) {
    ui.allocate_ui_with_layout(
        egui::vec2(170.0, 0.0),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            egui::Frame::none()
                .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
                .inner_margin(2.0)
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("color-elements")
                        .max_height(218.0)
                        .min_scrolled_height(218.0)
                        .show(ui, |ui| {
                            for (i, name) in COLOR_ELEMENTS.iter().enumerate() {
                                if ui.selectable_label(*selection == i, *name).clicked() {
                                    *selection = i;
                                }
                            }
                        });
                });
            ui.add_space(8.0);
            let idx = (*selection).min(s.colors.len().saturating_sub(1));
            draw_selected_colors(ui, s, idx);
            ui.add_space(4.0);
            group_box(ui, "Styles", |ui| {
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
                ui.checkbox(&mut s.colors[idx].bold, "Bold");
                ui.checkbox(&mut s.colors[idx].italic, "Italic");
                ui.checkbox(&mut s.colors[idx].underline, "Underlined");
            });
        },
    );
}

/// Draws foreground/background swatch pickers for one element.
fn draw_selected_colors(ui: &mut egui::Ui, s: &mut settings::Settings, idx: usize) {
    ui.horizontal(|ui| {
        ui.label("Foreground:");
        let changed = color_combo(
            ui,
            "element-fg",
            &mut s.colors[idx].fg,
            &mut s.theme_config.custom_colors,
        );
        if changed {
            verbose::log(
                "color-applied-to-element",
                format!(
                    "element={} channel=fg rgb={:?}",
                    s.colors[idx].name, s.colors[idx].fg
                ),
            );
        }
    });
    ui.horizontal(|ui| {
        ui.label("Background:");
        let changed = color_combo(
            ui,
            "element-bg",
            &mut s.colors[idx].bg,
            &mut s.theme_config.custom_colors,
        );
        if changed {
            verbose::log(
                "color-applied-to-element",
                format!(
                    "element={} channel=bg rgb={:?}",
                    s.colors[idx].name, s.colors[idx].bg
                ),
            );
        }
    });
}

/// Draws the separator and interactive live preview; clicks select elements.
fn draw_preview_column(ui: &mut egui::Ui, s: &settings::Settings, selection: &mut usize) {
    let (divider, _) = ui.allocate_exact_size(egui::vec2(1.0, 252.0), egui::Sense::hover());
    ui.painter().rect_filled(
        divider,
        0.0,
        ui.visuals().widgets.noninteractive.bg_stroke.color,
    );
    ui.vertical(|ui| {
        ui.label(egui::RichText::new("Live Preview").strong());
        ui.add_space(2.0);
        if let Some(clicked) = colors_preview(ui, s, 350.0) {
            *selection = clicked;
        }
        ui.weak("Click a line or token to select its color element.");
    });
}

/// Draws theme selector, save-as-name prompt and syntax file type options.
fn draw_theme_row(ui: &mut egui::Ui, s: &mut settings::Settings) {
    ui.horizontal_top(|ui| {
        draw_theme_controls(ui, s);
        ui.allocate_ui_with_layout(
            egui::vec2(342.0, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.checkbox(
                    &mut s.syntax_filetypes_enabled,
                    "Use syntax highlighting for the following file types:",
                );
                ui.add(egui::TextEdit::singleline(&mut s.syntax_filetypes).desired_width(336.0));
            },
        );
    });
}

/// Draws the save icon, theme combo box and inline save prompt.
fn draw_theme_controls(ui: &mut egui::Ui, s: &mut settings::Settings) {
    ui.allocate_ui_with_layout(
        egui::vec2(240.0, 0.0),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            ui.label("Select theme:");
            ui.horizontal(|ui| {
                let open_id = egui::Id::new("devcpp-color-save-open");
                let name_id = egui::Id::new("devcpp-color-save-name");
                let field_id = egui::Id::new("devcpp-color-save-field");
                let mut save_open = ui.data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
                if ui
                    .small_button("💾")
                    .on_hover_text("Save current colors as a named theme")
                    .clicked()
                {
                    save_open = true;
                    if ui
                        .data(|d| d.get_temp::<String>(name_id))
                        .unwrap_or_default()
                        .trim()
                        .is_empty()
                    {
                        let n = s.saved_themes.len() + 1;
                        ui.data_mut(|d| d.insert_temp(name_id, format!("My Theme {n}")));
                    }
                    ui.memory_mut(|m| m.request_focus(field_id));
                }
                draw_theme_combo(ui, s);
                ui.data_mut(|d| d.insert_temp(open_id, save_open));
                if save_open {
                    draw_save_theme_row(ui, s, open_id, name_id, field_id);
                }
            });
        },
    );
}

/// Draws the theme dropdown with built-in and saved themes.
fn draw_theme_combo(ui: &mut egui::Ui, s: &mut settings::Settings) {
    let current = if s.color_theme.is_empty() {
        "Dark".to_string()
    } else {
        s.color_theme.clone()
    };
    let mut chosen: Option<String> = None;
    egui::ComboBox::from_id_salt("color-theme")
        .selected_text(&current)
        .width(140.0)
        .show_ui(ui, |ui| {
            if ui
                .selectable_label(s.color_theme.is_empty(), "Dark")
                .clicked()
            {
                chosen = Some("Dark".to_string());
            }
            for name in THEMES {
                if *name == "Dark" {
                    continue;
                }
                if ui.selectable_label(s.color_theme == *name, *name).clicked() {
                    chosen = Some((*name).to_string());
                }
            }
            if !s.saved_themes.is_empty() {
                ui.separator();
                ui.weak("Saved themes");
                for theme in &s.saved_themes {
                    if ui
                        .selectable_label(s.color_theme == theme.name, &theme.name)
                        .clicked()
                    {
                        chosen = Some(theme.name.clone());
                    }
                }
            }
        });
    if let Some(name) = chosen {
        if s.saved_themes.iter().any(|t| t.name == name) {
            s.apply_saved_theme(&name);
        } else {
            s.apply_theme(&name);
        }
    }
}

/// Draws the inline name prompt used to save the current colors as a theme.
fn draw_save_theme_row(
    ui: &mut egui::Ui,
    s: &mut settings::Settings,
    open_id: egui::Id,
    name_id: egui::Id,
    field_id: egui::Id,
) {
    ui.vertical(|ui| {
        let mut name = ui
            .data(|d| d.get_temp::<String>(name_id))
            .unwrap_or_default();
        let resp = ui.add(
            egui::TextEdit::singleline(&mut name)
                .id(field_id)
                .desired_width(160.0)
                .hint_text("Theme name"),
        );
        ui.data_mut(|d| d.insert_temp(name_id, name.clone()));
        let entered = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let escaped = ui.input(|i| i.key_pressed(egui::Key::Escape));
        ui.horizontal(|ui| {
            if (ui.button("Save").clicked() || entered) && !name.trim().is_empty() {
                s.save_named_theme(&name);
                ui.data_mut(|d| d.insert_temp(open_id, false));
            }
            if ui.button("Cancel").clicked() || escaped {
                ui.data_mut(|d| d.insert_temp(open_id, false));
            }
        });
    });
}

/// Colors tab of the Editor Options dialog.
pub(crate) struct ColorsTab;

impl crate::ui::editor_options::SettingsTab for ColorsTab {
    fn title(&self) -> &'static str {
        "Colors"
    }
    fn show(
        &self,
        ui: &mut egui::Ui,
        settings: &mut settings::Settings,
        state: &mut crate::ui::editor_options::TabState,
    ) {
        editor_colors_tab(ui, settings, &mut state.selection);
    }
}
