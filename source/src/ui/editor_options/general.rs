//! General tab of the Editor Options dialog.

use crate::model::*;
use crate::settings;
use crate::ui::editor_options::previews::*;
use crate::ui::helpers::*;
use crate::widgets::color_picker::color_combo;
use eframe::egui;

/// Draws the General tab of Editor Options.
pub(crate) fn editor_general_tab(ui: &mut egui::Ui, s: &mut settings::Settings) {
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(470.0, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                group_box(ui, "Miscellaneous", |ui| {
                    ui.columns(2, |cols| {
                        cols[0].checkbox(&mut s.auto_indent, "Auto indent");
                        cols[0].checkbox(&mut s.indent_braces, "Add indent to { and }");
                        cols[0].checkbox(&mut s.insert_mode, "Default to insert mode");
                        cols[0].checkbox(
                            &mut s.search_at_cursor,
                            "Search for text at cursor by default",
                        );
                        cols[0].checkbox(&mut s.group_undo, "Group similar actions on undo/redo");
                        cols[0].checkbox(&mut s.insert_dropped_files, "Insert dropped files");
                        cols[0].checkbox(&mut s.show_hidden_chars, "Show hidden line characters");
                        cols[0].checkbox(&mut s.show_indent_guides, "Show indentation guides");
                        cols[0].checkbox(&mut s.highlight_active_guide, "Highlight active guide");
                        cols[0].checkbox(&mut s.classic_fold_markers, "Classic Dev-C++ fold boxes");
                        cols[0].checkbox(&mut s.trim_trailing, "Trim trailing spaces");
                        cols[1].checkbox(
                            &mut s.home_after_indent,
                            "Home places cursor after indentation",
                        );
                        cols[1].checkbox(&mut s.cursor_past_eof, "Cursor past EOF");
                        cols[1].checkbox(&mut s.cursor_past_eol, "Cursor past EOL");
                        cols[1].checkbox(&mut s.show_scrollbars, "Show scrollbars when needed");
                        cols[1].checkbox(&mut s.page_half, "Page Up/Down scrolls half a page");
                        cols[1].checkbox(&mut s.show_line_hint, "Show scroll line number hint");
                        cols[1].checkbox(&mut s.show_mouseover_hints, "Show mouseover hints");
                        cols[1].checkbox(&mut s.show_function_hints, "Show function hints");
                    });
                });
                ui.add_space(4.0);
                ui.columns(2, |cols| {
                    group_box(&mut cols[0], "Caret", |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Insert caret:");
                            egui::ComboBox::from_id_salt("insert-caret")
                                .selected_text(&s.insert_caret)
                                .width(105.0)
                                .show_ui(ui, |ui| {
                                    for name in ["Vertical Line", "Block", "Underline"] {
                                        ui.selectable_value(&mut s.insert_caret, name.into(), name);
                                    }
                                });
                        });
                        ui.horizontal(|ui| {
                            ui.label("Overwrite caret:");
                            egui::ComboBox::from_id_salt("overwrite-caret")
                                .selected_text(&s.overwrite_caret)
                                .width(105.0)
                                .show_ui(ui, |ui| {
                                    for name in ["Block", "Vertical Line", "Underline"] {
                                        ui.selectable_value(
                                            &mut s.overwrite_caret,
                                            name.into(),
                                            name,
                                        );
                                    }
                                });
                        });
                        ui.checkbox(
                            &mut s.highlight_matching,
                            "Highlight matching braces/parentheses",
                        );
                    });
                    group_box(&mut cols[1], "Right Margin", |ui| {
                        ui.checkbox(&mut s.right_margin_enabled, "Enabled");
                        ui.horizontal(|ui| {
                            ui.label("Width:");
                            ui.add(egui::DragValue::new(&mut s.right_margin_width).range(1..=500));
                            ui.add_space(8.0);
                            ui.label("Color:");
                            let mut rgb = named_color_rgba(&s.right_margin_color);
                            let before = rgb;
                            color_combo(
                                ui,
                                "right-margin-color",
                                &mut rgb,
                                &mut s.theme_config.custom_colors,
                            );
                            if rgb != before {
                                s.right_margin_color = color_choice_name_rgba(rgb);
                            }
                        });
                    });
                });
                ui.add_space(4.0);
                ui.columns(2, |cols| {
                    group_box(&mut cols[0], "Tabs", |ui| {
                        ui.checkbox(&mut s.use_tab_char, "Use tab character");
                        ui.checkbox(&mut s.tab_auto_indent, "Tab automatically indents");
                        ui.horizontal(|ui| {
                            ui.add_space(80.0);
                            ui.label("Tab size:");
                            ui.add(egui::DragValue::new(&mut s.tab_size).range(1..=16));
                        });
                    });
                    group_box(&mut cols[1], "Highlight Current Line", |ui| {
                        ui.checkbox(&mut s.highlight_current_line, "Enabled");
                        ui.horizontal(|ui| {
                            ui.add_space(60.0);
                            ui.label("Color:");
                            let mut rgb = named_color_rgba(&s.highlight_current_line_color);
                            let before = rgb;
                            color_combo(
                                ui,
                                "current-line-color",
                                &mut rgb,
                                &mut s.theme_config.custom_colors,
                            );
                            if rgb != before {
                                s.highlight_current_line_color = color_choice_name_rgba(rgb);
                            }
                        });
                    });
                });
            },
        );
        ui.add_space(6.0);
        ui.vertical(|ui| {
            ui.label(egui::RichText::new("Live Preview").strong());
            ui.add_space(2.0);
            let _ = live_editor_preview(ui, s, 340.0, false);
            ui.add_space(4.0);
            ui.weak("Updates with every display, caret, tab, margin and color setting.");
        });
    });
}

/// General tab of the Editor Options dialog.
pub(crate) struct GeneralTab;

impl crate::ui::editor_options::SettingsTab for GeneralTab {
    fn title(&self) -> &'static str {
        "General"
    }
    fn show(
        &self,
        ui: &mut egui::Ui,
        settings: &mut settings::Settings,
        _state: &mut crate::ui::editor_options::TabState,
    ) {
        editor_general_tab(ui, settings);
    }
}
