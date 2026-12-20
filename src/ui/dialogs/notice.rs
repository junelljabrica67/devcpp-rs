//! Simple information dialog ("Dev-C++" message box).

use crate::app::*;
use crate::ui::dialogs::{dialog_window, Dialog, DialogSpec};
use eframe::egui;

/// Information notice dialog showing a single message with an OK button.
pub struct NoticeDialog;

impl Dialog for NoticeDialog {
    /// Draws the notice window centered in the main window, draggable and clamped.
    fn show(&mut self, ctx: &egui::Context, app: &mut App) {
        let Some(text) = app.notice.clone() else {
            return;
        };
        let mut ok = false;
        let spec = DialogSpec::fixed("notice", "DevCpp-RS", [340.0, 140.0]);
        let (_, open) = dialog_window(ctx, app, &spec, |ui, _app| {
            ui.label(text);
            ui.add_space(6.0);
            if ui.button("OK").clicked() {
                ok = true;
            }
        });
        if ok || !open {
            app.notice = None;
            let _ = app.settings.save();
        }
    }

    /// Dismisses the notice.
    fn apply(&mut self, app: &mut App) {
        app.notice = None;
    }

    /// Dismisses the notice.
    fn cancel(&mut self, app: &mut App) {
        app.notice = None;
    }
}
