//! Project Manager side panel.

use crate::app::*;
use crate::symbols;
use eframe::egui::{self};

impl App {
    /// Draws the left project and class browser panel.
    pub(crate) fn side(&mut self, ui: &mut egui::Ui, out: &mut Option<Action>) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.left_page, 0, "Project");
            ui.selectable_value(&mut self.left_page, 1, "Classes");
            ui.selectable_value(&mut self.left_page, 2, "Debug");
        });
        ui.separator();
        let mut open = None;
        egui::ScrollArea::both()
            .auto_shrink(false)
            .show(ui, |ui| match self.left_page {
                1 => {
                    if let Some(tab) = self.tabs.get(self.active) {
                        for s in symbols::scan(&tab.text) {
                            ui.horizontal(|ui| {
                                ui.add_space(12.0 * s.depth as f32);
                                let mark = if s.is_type { "◆" } else { "ƒ" };
                                if ui
                                    .selectable_label(false, format!("{mark} {}", s.name))
                                    .clicked()
                                {
                                    self.goto = Some((s.line, 1, 0));
                                }
                            });
                        }
                    }
                }
                2 => {
                    ui.horizontal_wrapped(|ui| {
                        for (label, action) in [
                            ("Debug / Continue", Action::Debug),
                            ("Next Line", Action::NextLine),
                            ("Into", Action::StepInto),
                            ("Out", Action::StepOut),
                            ("Stop", Action::Stop),
                        ] {
                            if ui.button(label).clicked() {
                                *out = Some(action);
                            }
                        }
                        if ui.button("Add Watch").clicked() {
                            self.input.clear();
                            self.prompt = Some(Prompt::Watch);
                        }
                    });
                    ui.separator();
                    egui::Grid::new("left-debug-values")
                        .striped(true)
                        .num_columns(2)
                        .show(ui, |ui| {
                            for (name, value) in self.watches.iter().chain(&self.locals) {
                                ui.monospace(name);
                                ui.monospace(value);
                                ui.end_row();
                            }
                        });
                }
                _ => {
                    if let Some(p) = &self.project {
                        ui.strong(p.name());
                        for (i, file) in p.files().into_iter().enumerate() {
                            let name = file
                                .strip_prefix(p.dir())
                                .unwrap_or(&file)
                                .display()
                                .to_string();
                            let r = ui.selectable_label(
                                self.selected_unit == Some(i),
                                format!("  {name}"),
                            );
                            if r.clicked() {
                                self.selected_unit = Some(i);
                                open = Some(file);
                            }
                            r.context_menu(|ui| {
                                if ui.button("Remove from Project").clicked() {
                                    self.selected_unit = Some(i);
                                    *out = Some(Action::RemoveFromProject);
                                    ui.close_menu();
                                }
                            });
                        }
                    } else {
                        ui.weak("No project open");
                    }
                }
            });
        if let Some(f) = open {
            self.open(f);
        }
    }
}
