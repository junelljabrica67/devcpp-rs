//! Dialog trait, shared dialog window geometry and dialog windows.

/// Module confirm.
pub(crate) mod confirm;
/// Module notice.
pub(crate) mod notice;
/// Module options.
pub(crate) mod options;
/// Module progress.
pub(crate) mod progress;
/// Module prompt.
pub(crate) mod prompt;

use crate::app::App;
use eframe::egui;

/// Common lifecycle for every dialog window.
#[allow(dead_code)]
pub trait Dialog {
    /// Draws the dialog for the current frame.
    fn show(&mut self, ctx: &egui::Context, app: &mut App);
    /// Commits the dialog changes when the user confirms.
    fn apply(&mut self, app: &mut App);
    /// Discards the dialog changes when the user cancels.
    fn cancel(&mut self, app: &mut App);
}

/// Clamps a dialog top-left position so its title bar stays on screen.
fn clamp_dialog_pos(pos: [f32; 2], screen: egui::Rect) -> [f32; 2] {
    let max_x = (screen.right() - 80.0).max(screen.left());
    let max_y = (screen.bottom() - 40.0).max(screen.top());
    [
        pos[0].clamp(screen.left(), max_x),
        pos[1].clamp(screen.top(), max_y),
    ]
}

/// Computes where a dialog opens: its remembered position or centered in the
/// main window, always clamped to the visible screen.
fn initial_dialog_pos(
    app: &App,
    key: &str,
    default_size: [f32; 2],
    screen: egui::Rect,
) -> egui::Pos2 {
    if let Some(saved) = app.settings.dialog_position(key) {
        let p = clamp_dialog_pos(saved, screen);
        return egui::pos2(p[0], p[1]);
    }
    let center = screen.center();
    let x = (center.x - default_size[0] * 0.5).max(screen.left());
    let y = (center.y - default_size[1] * 0.5).max(screen.top());
    egui::pos2(x, y)
}

/// Identity and sizing rules for a reusable dialog window.
pub(crate) struct DialogSpec<'a> {
    /// Stable key used to remember the dialog's last position.
    pub key: &'a str,
    /// Window title shown in the title bar.
    pub title: &'a str,
    /// Whether the user may resize the dialog.
    pub resizable: bool,
    /// Smallest allowed inner size for resizable dialogs.
    pub min_size: [f32; 2],
    /// Initial size used when centering and sizing the dialog.
    pub default_size: [f32; 2],
}

impl<'a> DialogSpec<'a> {
    /// Creates a fixed-size dialog specification.
    pub fn fixed(key: &'a str, title: &'a str, default_size: [f32; 2]) -> Self {
        DialogSpec {
            key,
            title,
            resizable: false,
            min_size: [0.0, 0.0],
            default_size,
        }
    }

    /// Creates a resizable dialog specification with a minimum size.
    pub fn resizable(
        key: &'a str,
        title: &'a str,
        min_size: [f32; 2],
        default_size: [f32; 2],
    ) -> Self {
        DialogSpec {
            key,
            title,
            resizable: true,
            min_size,
            default_size,
        }
    }
}

/// Shows a non-modal, movable dialog described by `spec`: it opens centered
/// on the main window (or at its last dragged position), stays clamped to
/// the screen and stores its last position in settings. Returns the closure
/// result and whether the window is still open (false after its X button).
pub(crate) fn dialog_window<R>(
    ctx: &egui::Context,
    app: &mut App,
    spec: &DialogSpec<'_>,
    add: impl FnOnce(&mut egui::Ui, &mut App) -> R,
) -> (Option<R>, bool) {
    let screen = ctx.screen_rect();
    let default_pos = initial_dialog_pos(app, spec.key, spec.default_size, screen);
    let mut open = true;
    let result = {
        let mut window = egui::Window::new(spec.title)
            .id(egui::Id::new(("devcpp-dialog", spec.key)))
            .collapsible(false)
            .movable(true)
            .resizable(spec.resizable)
            .constrain_to(screen)
            .default_pos(default_pos)
            .open(&mut open);
        if spec.resizable {
            window = window
                .min_size(egui::vec2(spec.min_size[0], spec.min_size[1]))
                .default_size(egui::vec2(spec.default_size[0], spec.default_size[1]));
        }
        window.show(ctx, |ui| add(ui, app))
    };
    let inner = if let Some(response) = result {
        let rect = response.response.rect;
        let pos = clamp_dialog_pos([rect.left(), rect.top()], screen);
        app.settings.set_dialog_position(spec.key, pos);
        response.inner
    } else {
        None
    };
    (inner, open)
}

impl App {
    /// Draws all active dialogs in z-order.
    pub(crate) fn dialogs(&mut self, ctx: &egui::Context) {
        if self.options.is_none() {
            crate::widgets::color_picker::reset_color_pickers(ctx);
        }
        if self.options.is_some() {
            let mut dialog = options::OptionsDialog;
            dialog.show(ctx, self);
        }
        if self.prompt.is_some() {
            let mut dialog = prompt::PromptDialog;
            dialog.show(ctx, self);
        }
        if self.confirm.is_some() {
            let mut dialog = confirm::ConfirmDialog;
            dialog.show(ctx, self);
        }
        if self.notice.is_some() {
            let mut dialog = notice::NoticeDialog;
            dialog.show(ctx, self);
        }
        if self.progress_open {
            let mut dialog = progress::ProgressDialog;
            dialog.show(ctx, self);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dialog_clamping_keeps_title_bar_on_screen() {
        let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1000.0, 700.0));
        assert_eq!(clamp_dialog_pos([100.0, 120.0], screen), [100.0, 120.0]);
        assert_eq!(clamp_dialog_pos([-200.0, -50.0], screen), [0.0, 0.0]);
        assert_eq!(clamp_dialog_pos([5000.0, 5000.0], screen), [920.0, 660.0]);
    }
}
