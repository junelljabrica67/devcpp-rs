//! Completion tab of the Editor Options dialog.

use crate::model::*;
use crate::settings;
use crate::ui::editor_options::previews::*;
use crate::ui::helpers::*;
use eframe::egui;

/// Draws the Completion tab of Editor Options.
pub(crate) fn editor_completion_tab(
    ui: &mut egui::Ui,
    s: &mut settings::Settings,
    subtab: &mut usize,
    selection: &mut usize,
) {
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(egui::vec2(440.0, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
            tab_strip(ui, &["Code Completion", "Custom Items", "Symbol Completion"], subtab);
            if *subtab > 2 { *subtab = 0; }
            match *subtab {
                0 => {
                    ui.checkbox(&mut s.theme_config.ac_enabled, "Enable symbol completion");
                    ui.add_space(4.0);
                    group_box(ui, "Completion behavior", |ui| {
                        egui::Grid::new("completion-behavior").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
                            ui.label("Minimum prefix length:");
                            ui.add(egui::DragValue::new(&mut s.theme_config.ac_min_prefix).range(1..=5));
                            ui.end_row();
                            ui.label("Maximum popup items:");
                            ui.add(egui::DragValue::new(&mut s.completion_max_items).range(1..=500));
                            ui.end_row();
                        });
                        ui.checkbox(&mut s.completion_fuzzy, "Fuzzy matching (match non-prefix subsequences)");
                        ui.checkbox(&mut s.completion_show_details, "Show signatures and descriptions in the popup");
                    });
                    ui.add_space(4.0);
                    group_box(ui, "Specific completion options", |ui| {
                        ui.add_enabled_ui(s.theme_config.ac_enabled, |ui| {
                            ui.checkbox(&mut s.complete_braces, "Complete braces '{'");
                            ui.checkbox(&mut s.complete_parens, "Complete parentheses '()'");
                            ui.checkbox(&mut s.complete_includes, "Complete includes '<>'");
                            ui.checkbox(&mut s.complete_brackets, "Complete square braces '[]'");
                            ui.checkbox(&mut s.complete_multiline_comments, "Complete multiline comments '/*'");
                            ui.checkbox(&mut s.complete_single_quotes, "Complete single quotes ''");
                            ui.checkbox(&mut s.complete_double_quotes, "Complete double quotes \"\"");
                        });
                    });
                    ui.add_space(4.0);
                    ui.checkbox(&mut s.delete_closing, "Delete closing character when deleting opening character");
                }
                1 => {
                    ui.label("Define your own completion items. Insert may use $0 to place the caret; an empty Insert uses the Label.");
                    ui.add_space(4.0);
                    let mut add = false;
                    let mut remove = false;
                    let mut up = false;
                    let mut down = false;
                    ui.horizontal(|ui| {
                        if ui.add(egui::Button::new("Add Item").min_size(egui::vec2(78.0, 22.0))).clicked() {
                            add = true;
                        }
                        if ui.add_enabled(!s.custom_completions.is_empty(), egui::Button::new("Remove").min_size(egui::vec2(70.0, 22.0))).clicked() {
                            remove = true;
                        }
                        if ui.add_enabled(*selection > 0 && !s.custom_completions.is_empty(), egui::Button::new("Up").min_size(egui::vec2(44.0, 22.0))).clicked() {
                            up = true;
                        }
                        if ui.add_enabled(*selection + 1 < s.custom_completions.len(), egui::Button::new("Down").min_size(egui::vec2(52.0, 22.0))).clicked() {
                            down = true;
                        }
                    });
                    if add {
                        let n = s.custom_completions.len() + 1;
                        let label = format!("my_item{n}");
                        s.custom_completions.push(CustomCompletion::new(
                            &label, "", "Custom completion", "identifier",
                        ));
                        *selection = s.custom_completions.len() - 1;
                    } else if remove && !s.custom_completions.is_empty() {
                        let idx = (*selection).min(s.custom_completions.len() - 1);
                        s.custom_completions.remove(idx);
                        *selection = idx.min(s.custom_completions.len().saturating_sub(1));
                    } else if up && *selection > 0 && *selection < s.custom_completions.len() {
                        s.custom_completions.swap(*selection, *selection - 1);
                        *selection -= 1;
                    } else if down && *selection + 1 < s.custom_completions.len() {
                        s.custom_completions.swap(*selection, *selection + 1);
                        *selection += 1;
                    }
                    ui.add_space(4.0);
                    *selection = (*selection).min(s.custom_completions.len().saturating_sub(1));
                    egui::Frame::none()
                        .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
                        .inner_margin(2.0)
                        .show(ui, |ui| {
                            ui.set_min_width(418.0);
                            egui::ScrollArea::vertical().id_salt("custom-completions")
                                .max_height(126.0).min_scrolled_height(126.0).show(ui, |ui| {
                                if s.custom_completions.is_empty() {
                                    ui.weak("No custom completion items yet. Click Add Item to create one.");
                                }
                                for (i, item) in s.custom_completions.iter().enumerate() {
                                    let mark = if *selection == i { "●" } else { "○" };
                                    let insert = item.insert.replace('\n', "\\n");
                                    let label = format!("{mark} {}  [{}]  {}", item.label, item.kind, insert);
                                    if ui.selectable_label(*selection == i, label).clicked() {
                                        *selection = i;
                                    }
                                }
                            });
                        });
                    ui.add_space(6.0);
                    if let Some(item) = s.custom_completions.get_mut(*selection) {
                        egui::Grid::new("custom-comp-edit").num_columns(2).spacing([8.0, 5.0]).show(ui, |ui| {
                            ui.label("Label:");
                            ui.add(egui::TextEdit::singleline(&mut item.label).desired_width(300.0));
                            ui.end_row();
                            ui.label("Insert:");
                            ui.add(egui::TextEdit::singleline(&mut item.insert).desired_width(300.0)
                                .hint_text("text to insert, $0 = caret position"));
                            ui.end_row();
                            ui.label("Description:");
                            ui.add(egui::TextEdit::singleline(&mut item.description).desired_width(300.0));
                            ui.end_row();
                            ui.label("Kind:");
                            let kind_text = item.kind.clone();
                            egui::ComboBox::from_id_salt("custom-comp-kind")
                                .selected_text(if kind_text.is_empty() { "(default)" } else { &kind_text })
                                .width(140.0).show_ui(ui, |ui| {
                                    for kind in ["keyword", "function", "type", "identifier", "macro", "directive", "header"] {
                                        ui.selectable_value(&mut item.kind, kind.to_string(), kind);
                                    }
                                });
                            ui.end_row();
                        });
                        ui.add_space(4.0);
                        ui.weak("Tip: $0 marks the caret after insertion. Empty Insert inserts the Label.");
                    }
                }
                _ => {
                    ui.checkbox(&mut s.theme_config.ac_enabled, "Enable symbol completion");
                    ui.add_space(4.0);
                    ui.label("Symbol completion lists identifiers from the open files, the project, the standard library and your custom items.");
                    ui.add_space(6.0);
                    ui.checkbox(&mut s.show_function_hints, "Show function signatures in completion hints");
                    ui.checkbox(&mut s.show_mouseover_hints, "Show mouseover hints");
                    ui.add_space(6.0);
                    group_box(ui, "How it works", |ui| {
                        ui.weak("Type an identifier prefix to open the popup, or press Ctrl+Space anywhere.");
                        ui.weak("Enter or Tab inserts the highlighted item; Up/Down moves the selection; Esc closes the popup.");
                        ui.weak("Soft fuzzy matching ranks exact matches, then prefixes, then subsequences.");
                    });
                }
            }
        });
        ui.add_space(6.0);
        ui.vertical(|ui| {
            ui.label(egui::RichText::new("Live Completion Preview").strong());
            ui.add_space(2.0);
            let focus = if *subtab == 1 && !s.custom_completions.is_empty() { Some(*selection) } else { None };
            completion_preview(ui, s, 350.0, focus);
            ui.add_space(4.0);
            ui.weak("Generated from the current settings, typed prefix and custom items.");
        });
    });
}

/// Completion tab of the Editor Options dialog.
pub(crate) struct CompletionTab;

impl crate::ui::editor_options::SettingsTab for CompletionTab {
    fn title(&self) -> &'static str {
        "Completion"
    }
    fn show(
        &self,
        ui: &mut egui::Ui,
        settings: &mut settings::Settings,
        state: &mut crate::ui::editor_options::TabState,
    ) {
        editor_completion_tab(ui, settings, &mut state.subtab, &mut state.selection);
    }
}
