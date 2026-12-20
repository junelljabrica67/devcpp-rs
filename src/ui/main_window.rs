//! Main window frame: menu bar, toolbar, dock panels, editor area and dialogs.

use crate::app::*;
use eframe::egui;

impl App {
    /// Draws one frame of the main application window.
    pub(crate) fn main_window(&mut self, ctx: &egui::Context, action: &mut Option<Action>) {
        self.top_bar(ctx, action);
        self.status_bar(ctx);
        self.bottom_area(ctx, action);
        self.project_dock(ctx, action);
        self.editor_area(ctx);
        self.dialogs(ctx);
    }

    /// Draws the top menu bar and optional icon toolbar.
    fn top_bar(&mut self, ctx: &egui::Context, action: &mut Option<Action>) {
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            self.menus(ui, action);
            if !self.hide_toolbar && (!self.fullscreen || self.settings.toolbars_fullscreen) {
                self.toolbar(ui, action);
            }
        });
    }

    /// Draws the optional status bar with cursor and document statistics.
    fn status_bar(&mut self, ctx: &egui::Context) {
        if !self.settings.show_statusbar {
            return;
        }
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            let Some(t) = self.tabs.get(self.active) else {
                return;
            };
            ui.horizontal(|ui| {
                let fields = [
                    format!("Line: {}", t.cursor.0),
                    format!("Col: {}", t.cursor.1),
                    format!("Sel: {}", t.selected),
                    format!("Lines: {}", t.text.split('\n').count()),
                    format!("Length: {}", t.text.len()),
                ];
                for field in fields {
                    ui.label(field);
                    ui.separator();
                }
            });
        });
    }

    /// Draws the floating or docked compilation report panel and bottom tabs.
    fn bottom_area(&mut self, ctx: &egui::Context, action: &mut Option<Action>) {
        if self.floating_report {
            self.report_window(ctx, action);
        } else if !self.hide_bottom {
            let height = self.settings.output_height.max(40.0);
            let panel = egui::TopBottomPanel::bottom("bottom")
                .resizable(true)
                .default_height(height)
                .show(ctx, |ui| self.bottom(ui, action));
            self.settings.output_height = panel.response.rect.height().max(40.0);
        }
        if self.settings.tab_location == "Bottom" {
            egui::TopBottomPanel::bottom("editor_tabs").show(ctx, |ui| self.tab_bar(ui));
        }
    }

    /// Draws the floating report window and stores its rectangle.
    fn report_window(&mut self, ctx: &egui::Context, action: &mut Option<Action>) {
        let mut open = true;
        let saved = self.settings.report_window_rect;
        let size = if saved[2] >= 80.0 && saved[3] >= 60.0 {
            [saved[2], saved[3]]
        } else {
            [560.0, 260.0]
        };
        let mut window = egui::Window::new("Report")
            .default_size(size)
            .open(&mut open);
        if saved[2] >= 80.0 && saved[3] >= 60.0 {
            window = window.default_pos([saved[0], saved[1]]);
        }
        if let Some(r) = window.show(ctx, |ui| self.bottom(ui, action)) {
            let rect = r.response.rect;
            self.settings.report_window_rect =
                [rect.min.x, rect.min.y, rect.width(), rect.height()];
        }
        if !open {
            self.floating_report = false;
        }
    }

    /// Draws the floating or docked left project manager.
    fn project_dock(&mut self, ctx: &egui::Context, action: &mut Option<Action>) {
        if self.floating_project {
            let mut open = true;
            let saved = self.settings.project_window_rect;
            let size = if saved[2] >= 80.0 && saved[3] >= 60.0 {
                [saved[2], saved[3]]
            } else {
                [230.0, 380.0]
            };
            let mut window = egui::Window::new("Project Manager")
                .default_size(size)
                .open(&mut open);
            if saved[2] >= 80.0 && saved[3] >= 60.0 {
                window = window.default_pos([saved[0], saved[1]]);
            }
            if let Some(r) = window.show(ctx, |ui| self.side(ui, action)) {
                let rect = r.response.rect;
                self.settings.project_window_rect =
                    [rect.min.x, rect.min.y, rect.width(), rect.height()];
            }
            if !open {
                self.floating_project = false;
            }
        } else if !self.hide_project {
            let width = self.settings.project_width.max(80.0);
            let panel = egui::SidePanel::left("project")
                .resizable(true)
                .default_width(width)
                .show(ctx, |ui| self.side(ui, action));
            self.settings.project_width = panel.response.rect.width().max(80.0);
        }
    }

    /// Draws the central editor or side-by-side editors.
    fn editor_area(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.other_view {
                ui.columns(2, |cols| {
                    self.editor(&mut cols[0]);
                    self.other_editor(&mut cols[1]);
                });
            } else {
                self.editor(ui);
            }
        });
    }
}
