//! Bottom output panel (compiler, log, debugger, results).

use crate::app::*;
use crate::compiler::Severity;
use eframe::egui::{self};
use std::path::PathBuf;

impl App {
    /// Draws the bottom output panel.
    pub(crate) fn bottom(&mut self, ui: &mut egui::Ui, out: &mut Option<Action>) {
        ui.horizontal(|ui| {
            ui.selectable_value(
                &mut self.pane,
                Pane::Compiler,
                format!("Compiler ({})", self.messages.len()),
            );
            ui.selectable_value(&mut self.pane, Pane::Log, "Compile Log");
            ui.selectable_value(&mut self.pane, Pane::Debug, "Debug");
            ui.selectable_value(
                &mut self.pane,
                Pane::Results,
                format!("Find Results ({})", self.results.len()),
            );
        });
        ui.separator();
        let mut jump: Option<(PathBuf, usize, usize)> = None;
        if self.pane == Pane::Debug {
            ui.horizontal(|ui| {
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
        }
        egui::ScrollArea::both()
            .auto_shrink(false)
            .show(ui, |ui| match self.pane {
                Pane::Log => {
                    ui.add(egui::Label::new(egui::RichText::new(&self.log).monospace()).extend());
                }
                Pane::Debug => {
                    egui::Grid::new("values")
                        .striped(true)
                        .num_columns(2)
                        .show(ui, |ui| {
                            for (name, value) in self.watches.iter().chain(&self.locals) {
                                ui.monospace(name);
                                ui.monospace(value);
                                ui.end_row();
                            }
                        });
                    ui.add(
                        egui::Label::new(egui::RichText::new(&self.debug_log).monospace()).extend(),
                    );
                }
                Pane::Compiler => {
                    egui::Grid::new("messages")
                        .striped(true)
                        .num_columns(4)
                        .min_col_width(50.0)
                        .show(ui, |ui| {
                            for h in ["Line", "Col", "File", "Message"] {
                                ui.strong(h);
                            }
                            ui.end_row();
                            for m in &self.messages {
                                let color = match m.severity {
                                    Severity::Error => egui::Color32::from_rgb(0xb0, 0x20, 0x20),
                                    Severity::Warning => egui::Color32::from_rgb(0xa0, 0x70, 0x10),
                                    Severity::Note => egui::Color32::from_rgb(0x60, 0x60, 0x60),
                                };
                                ui.label(m.line.to_string());
                                ui.label(m.col.to_string());
                                ui.label(m.file.display().to_string());
                                let text = egui::RichText::new(&m.text).color(color);
                                if ui
                                    .add(
                                        egui::Label::new(text).extend().sense(egui::Sense::click()),
                                    )
                                    .clicked()
                                {
                                    jump = Some((m.file.clone(), m.line, m.col));
                                }
                                ui.end_row();
                            }
                        });
                }
                Pane::Results => {
                    for (file, line, text) in &self.results {
                        let row = format!("{}:{line}:  {text}", file.display());
                        if ui
                            .add(egui::Label::new(row).extend().sense(egui::Sense::click()))
                            .clicked()
                        {
                            jump = Some((file.clone(), *line, 1));
                        }
                    }
                }
            });
        if let Some((file, line, col)) = jump {
            if file.is_file() {
                self.open(file);
                self.goto = Some((line, col, 0));
            }
        }
    }
}
