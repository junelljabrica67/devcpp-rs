//! In-app Yes / No / Cancel question (used for "Save changes to ...?").

use crate::app::*;
use crate::ui::dialogs::{dialog_window, Dialog, DialogSpec};
use eframe::egui;

/// Question dialog drawn inside the application, so no external program is needed.
pub struct ConfirmDialog;

impl Dialog for ConfirmDialog {
    /// Draws the question and, once answered, continues the waiting operation.
    fn show(&mut self, ctx: &egui::Context, app: &mut App) {
        let Some((text, cancel)) = app.confirm.as_ref().map(|c| (c.text.clone(), c.cancel)) else {
            return;
        };
        let mut answer = None;
        let spec = DialogSpec::fixed("confirm", "DevCpp-RS", [380.0, 130.0]);
        let (_, open) = dialog_window(ctx, app, &spec, |ui, _app| {
            ui.label(text);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Yes").clicked() {
                    answer = Some(rfd::MessageDialogResult::Yes);
                }
                if ui.button("No").clicked() {
                    answer = Some(rfd::MessageDialogResult::No);
                }
                if cancel && ui.button("Cancel").clicked() {
                    answer = Some(rfd::MessageDialogResult::Cancel);
                }
            });
        });
        if answer.is_none() && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            answer = Some(rfd::MessageDialogResult::Cancel);
        }
        if !open && answer.is_none() {
            answer = Some(rfd::MessageDialogResult::Cancel);
        }
        let Some(answer) = answer else {
            return;
        };
        let Some(confirm) = app.confirm.take() else {
            return;
        };
        if answer == rfd::MessageDialogResult::Cancel {
            return;
        }
        app.pending_answer = Some(answer);
        app.resume(ctx, confirm.resume);
        ctx.request_repaint();
    }

    /// Nothing to commit: answers are handled as soon as a button is clicked.
    fn apply(&mut self, _app: &mut App) {}

    /// Dismisses the question as if Cancel had been pressed.
    fn cancel(&mut self, app: &mut App) {
        app.confirm = None;
    }
}
