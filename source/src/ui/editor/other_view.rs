//! The secondary ("other view") editor pane.

use super::*;

impl App {
    /// Draws the secondary editor pane.
    pub(crate) fn other_editor(&mut self, ui: &mut egui::Ui) {
        let Some(index) = self.other_tab else {
            EditorStyle::clear_layout_cache(ui.ctx(), &[style::OTHER_PANE]);
            ui.vertical_centered(|ui| {
                ui.add_space(60.0);
                ui.label("Other View");
                ui.weak(
                    "Open another file to show it here. Use View > Move To Other View to toggle.",
                );
            });
            return;
        };
        if index >= self.tabs.len() || index == self.active {
            self.other_tab = None;
            return;
        }
        self.other_view_header(ui, index);
        ui.separator();
        let st = EditorStyle::from_settings(&self.settings, &self.tabs[index].name);
        egui::Frame::none()
            .fill(st.bg)
            .inner_margin(4.0)
            .show(ui, |ui| {
                ui.visuals_mut().text_cursor.stroke.color = if st.dark {
                    Color32::WHITE
                } else {
                    Color32::BLACK
                };
                let tab = &mut self.tabs[index];
                let mut layouter = st.layouter(egui::Id::new(style::OTHER_PANE));
                egui::ScrollArea::both()
                    .id_salt(("other-view", tab.id))
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        let before = tab.text.clone();
                        let response = ui.add(
                            egui::TextEdit::multiline(&mut tab.text)
                                .code_editor()
                                .frame(false)
                                .desired_width(f32::INFINITY)
                                .desired_rows(40)
                                .layouter(&mut layouter),
                        );
                        if response.changed() {
                            crate::ui::editor::fold::remap_after_change(
                                &mut tab.collapsed_folds,
                                &before,
                                &tab.text,
                            );
                        }
                    });
            });
    }

    fn other_view_header(&mut self, ui: &mut egui::Ui, index: usize) {
        let (name, modified) = (self.tabs[index].name.clone(), self.tabs[index].modified());
        ui.horizontal(|ui| {
            ui.strong(format!("{}{}", if modified { "[*] " } else { "" }, name));
            if ui.small_button("Close View").clicked() {
                self.other_view = false;
                self.other_tab = None;
            }
        });
    }
}
