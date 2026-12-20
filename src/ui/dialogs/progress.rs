//! Compilation progress dialog.

use crate::app::App;
use crate::ui::dialogs::{dialog_window, Dialog, DialogSpec};
use eframe::egui;

/// Progress dialog shown while a build runs or after it completes.
pub struct ProgressDialog;

impl ProgressDialog {
    /// Draws the progress window and handles its OK/Abort buttons.
    fn draw(&self, ctx: &egui::Context, app: &mut App) {
        let mut close = false;
        let mut abort = false;
        let spec = DialogSpec::fixed("progress", "Compilation Progress", [360.0, 160.0]);
        let (_, open) = dialog_window(ctx, app, &spec, |ui, app| {
            ui.set_min_width(300.0);
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.add_space(6.0);
                if app.job.is_some() {
                    ui.spinner();
                } else {
                    let failed = app.progress_text.contains("error")
                        || app.progress_text.contains("aborted");
                    ui.label(if failed { "✖" } else { "✔" });
                }
                ui.label(&app.progress_text);
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if app.job.is_some() {
                        if ui.button("Abort Compilation").clicked() {
                            abort = true;
                        }
                    } else if ui.button("OK").clicked() {
                        close = true;
                    }
                });
            });
        });
        if !open {
            close = true;
        }
        if abort {
            app.abort_job();
        }
        if close {
            app.progress_open = false;
            let _ = app.settings.save();
        }
    }
}

impl Dialog for ProgressDialog {
    /// Draws the active compilation progress window.
    fn show(&mut self, ctx: &egui::Context, app: &mut App) {
        if app.progress_open && app.settings.show_progress {
            self.draw(ctx, app);
        }
    }

    /// Closes the progress window.
    fn apply(&mut self, app: &mut App) {
        app.progress_open = false;
    }

    /// Closes the progress window on cancel.
    fn cancel(&mut self, app: &mut App) {
        app.progress_open = false;
    }
}
