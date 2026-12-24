//! Snippets tab of the Editor Options dialog.

use crate::model::*;
use crate::settings;
use crate::ui::editor_options::previews::*;
use crate::ui::helpers::*;
use eframe::egui;

/// Draws the Snippets tab of Editor Options.
pub(crate) fn editor_snippets_tab(
    ui: &mut egui::Ui,
    s: &mut settings::Settings,
    subtab: &mut usize,
    selection: &mut usize,
) {
    tab_strip(ui, &["Inserts", "Default Source"], subtab);
    if *subtab == 1 {
        ui.label("Default source inserted into every new source file (live preview, editable):");
        ui.add_space(2.0);
        let preview_settings = s.clone();
        code_preview(
            ui,
            &preview_settings,
            &mut s.default_source,
            14,
            "default-source-preview",
        );
        return;
    }
    if s.snippets.is_empty() {
        s.snippets = settings::default_snippets();
    }
    *selection = (*selection).min(s.snippets.len().saturating_sub(1));
    let table_width = (ui.available_width() - 110.0).max(280.0);
    let mut add = false;
    let mut remove = false;
    ui.horizontal_top(|ui| {
        egui::Frame::none()
            .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
            .inner_margin(2.0)
            .show(ui, |ui| {
                ui.set_min_width(table_width - 6.0);
                egui::ScrollArea::vertical()
                    .id_salt("snippet-table")
                    .max_height(152.0)
                    .min_scrolled_height(152.0)
                    .show(ui, |ui| {
                        egui::Grid::new("snippet-grid")
                            .num_columns(3)
                            .spacing([6.0, 2.0])
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("Menu Text").strong().size(12.0));
                                ui.label(egui::RichText::new("Section").strong().size(12.0));
                                ui.label(egui::RichText::new("Description").strong().size(12.0));
                                ui.end_row();
                                for (i, sn) in s.snippets.iter().enumerate() {
                                    let sel = *selection == i;
                                    if ui.selectable_label(sel, &sn.menu_text).clicked() {
                                        *selection = i;
                                    }
                                    if ui.selectable_label(sel, sn.section.to_string()).clicked() {
                                        *selection = i;
                                    }
                                    if ui.selectable_label(sel, &sn.description).clicked() {
                                        *selection = i;
                                    }
                                    ui.end_row();
                                }
                            });
                    });
            });
        ui.allocate_ui_with_layout(
            egui::vec2(96.0, 0.0),
            egui::Layout::top_down(egui::Align::Center),
            |ui| {
                if ui
                    .add(egui::Button::new("Add").min_size(egui::vec2(78.0, 22.0)))
                    .clicked()
                {
                    add = true;
                }
                ui.add_space(4.0);
                if ui
                    .add_enabled(
                        !s.snippets.is_empty(),
                        egui::Button::new("Remove").min_size(egui::vec2(78.0, 22.0)),
                    )
                    .clicked()
                {
                    remove = true;
                }
            },
        );
    });
    if add {
        s.snippets
            .push(Snippet::new("New Snippet", 2, "New snippet", ""));
        *selection = s.snippets.len() - 1;
    } else if remove && !s.snippets.is_empty() {
        let idx = (*selection).min(s.snippets.len() - 1);
        s.snippets.remove(idx);
        *selection = idx.min(s.snippets.len().saturating_sub(1));
    }
    ui.add_space(6.0);
    ui.label(
        egui::RichText::new("Live Preview (editable, uses the current editor colors and fonts)")
            .strong()
            .size(12.0),
    );
    ui.add_space(2.0);
    let preview_settings = s.clone();
    let idx = (*selection).min(s.snippets.len().saturating_sub(1));
    if let Some(sn) = s.snippets.get_mut(idx) {
        code_preview(ui, &preview_settings, &mut sn.code, 8, "snippet-preview");
    }
}

/// Snippets tab of the Editor Options dialog.
pub(crate) struct SnippetsTab;

impl crate::ui::editor_options::SettingsTab for SnippetsTab {
    fn title(&self) -> &'static str {
        "Snippets"
    }
    fn show(
        &self,
        ui: &mut egui::Ui,
        settings: &mut settings::Settings,
        state: &mut crate::ui::editor_options::TabState,
    ) {
        editor_snippets_tab(ui, settings, &mut state.subtab, &mut state.selection);
    }
}
