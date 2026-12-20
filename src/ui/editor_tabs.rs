//! Editor tab strip and file-tab rendering.

use crate::app::*;
use crate::compiler::Severity;
use eframe::egui::{self, Color32};

impl App {
    /// Draws the editor tab bar.
    pub(crate) fn tab_bar(&mut self, ui: &mut egui::Ui) {
        let mut select = None;
        let mut close = None;
        let multiline = self.settings.multiline_tabs;
        let theme = self.settings.theme_config.clone();
        let rgb = |c: crate::model::Rgba| Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]);
        let font = egui::FontId::proportional(12.0);
        let bar_bg = rgb(theme.tab_bar_bg);
        let tabs = &self.tabs;
        let active = self.active;
        let messages = &self.messages;
        egui::Frame::none()
            .fill(bar_bg)
            .inner_margin(egui::Margin::symmetric(2.0, 2.0))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                egui::ScrollArea::horizontal()
                    .id_salt("tab_strip")
                    .show(ui, |ui| {
                        let add_tabs =
                            |ui: &mut egui::Ui,
                             select: &mut Option<usize>,
                             close: &mut Option<usize>| {
                                for (i, t) in tabs.iter().enumerate() {
                                    let has_error = t.path.as_ref().is_some_and(|p| {
                                        messages
                                            .iter()
                                            .any(|m| m.severity == Severity::Error && &m.file == p)
                                    });
                                    let has_warning = t.path.as_ref().is_some_and(|p| {
                                        messages.iter().any(|m| {
                                            m.severity == Severity::Warning && &m.file == p
                                        })
                                    });
                                    let prefix = if has_error {
                                        "● "
                                    } else if has_warning {
                                        "▲ "
                                    } else {
                                        ""
                                    };
                                    let label = format!("{prefix}{}", t.name);
                                    let fg = if has_error {
                                        Color32::from_rgb(0xb0, 0x20, 0x20)
                                    } else if has_warning {
                                        Color32::from_rgb(0xa0, 0x70, 0x10)
                                    } else if i == active {
                                        rgb(theme.tab_active_fg)
                                    } else {
                                        rgb(theme.tab_inactive_fg)
                                    };
                                    let galley =
                                        ui.fonts(|f| f.layout_no_wrap(label, font.clone(), fg));
                                    let text_w = galley.size().x;
                                    let modified_w = if t.modified() { 11.0 } else { 0.0 };
                                    let close_w = if theme.tab_show_close { 18.0 } else { 0.0 };
                                    let width = 10.0 + text_w + modified_w + close_w + 6.0;
                                    let (rect, r) = ui.allocate_exact_size(
                                        egui::vec2(width, 24.0),
                                        egui::Sense::click(),
                                    );
                                    let bg = if i == active {
                                        rgb(theme.tab_active_bg)
                                    } else if r.hovered() {
                                        rgb(theme.tab_hover_bg)
                                    } else {
                                        rgb(theme.tab_inactive_bg)
                                    };
                                    ui.painter().rect_filled(rect, 2.0_f32, bg);
                                    ui.painter().galley(
                                        egui::pos2(
                                            rect.left() + 8.0,
                                            rect.center().y - galley.size().y * 0.5,
                                        ),
                                        galley,
                                        fg,
                                    );
                                    if t.modified() {
                                        ui.painter().circle_filled(
                                            egui::pos2(
                                                rect.left() + 8.0 + text_w + 5.0,
                                                rect.center().y,
                                            ),
                                            3.0_f32,
                                            rgb(theme.tab_modified),
                                        );
                                    }
                                    let mut close_hovered = false;
                                    if theme.tab_show_close {
                                        let close_rect = egui::Rect::from_center_size(
                                            egui::pos2(rect.right() - 11.0, rect.center().y),
                                            egui::vec2(16.0, 16.0),
                                        );
                                        close_hovered = r.hovered()
                                            && ui
                                                .ctx()
                                                .pointer_hover_pos()
                                                .is_some_and(|p| close_rect.contains(p));
                                        let close_color = if close_hovered {
                                            theme.tab_close_hover
                                        } else {
                                            theme.tab_close
                                        };
                                        ui.painter().text(
                                            close_rect.center(),
                                            egui::Align2::CENTER_CENTER,
                                            "×",
                                            egui::FontId::proportional(13.0),
                                            rgb(close_color),
                                        );
                                        if r.clicked() {
                                            let close_click = ui
                                                .ctx()
                                                .pointer_interact_pos()
                                                .is_some_and(|p| close_rect.contains(p));
                                            if close_click {
                                                *close = Some(i);
                                            } else if i != active {
                                                *select = Some(i);
                                            }
                                        }
                                    } else if r.clicked() && i != active {
                                        *select = Some(i);
                                    }
                                    if r.middle_clicked() {
                                        *close = Some(i);
                                    }
                                    if i == active {
                                        let th = theme.tab_indicator_thickness.clamp(1, 6) as f32;
                                        let irect = if theme.tab_indicator_pos == "Bottom" {
                                            egui::Rect::from_min_max(
                                                egui::pos2(rect.left(), rect.bottom() - th),
                                                egui::pos2(rect.right(), rect.bottom()),
                                            )
                                        } else {
                                            egui::Rect::from_min_max(
                                                egui::pos2(rect.left(), rect.top()),
                                                egui::pos2(rect.right(), rect.top() + th),
                                            )
                                        };
                                        ui.painter().rect_filled(
                                            irect,
                                            0.0_f32,
                                            rgb(theme.tab_indicator),
                                        );
                                    }
                                    if has_error {
                                        r.on_hover_text("This file contains compile errors");
                                    } else if has_warning {
                                        r.on_hover_text("This file contains compiler warnings");
                                    } else if close_hovered {
                                        r.on_hover_text(format!("Close {}", t.name));
                                    }
                                    ui.add_space(2.0);
                                }
                            };
                        if multiline {
                            ui.horizontal_wrapped(|ui| add_tabs(ui, &mut select, &mut close));
                        } else {
                            ui.horizontal(|ui| add_tabs(ui, &mut select, &mut close));
                        }
                    });
            });
        if let Some(i) = select {
            self.activate(i);
        }
        if let Some(i) = close {
            self.close(i);
            self.completion = None;
            self.completion_suppress = None;
            self.completion_due = None;
            self.goto = None;
        }
    }
}
