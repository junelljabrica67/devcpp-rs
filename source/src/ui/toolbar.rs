//! Icon toolbar beneath the menu bar with overflow handling.

use crate::app::*;
use crate::symbols;
use eframe::egui::{self};

/// One toolbar entry: an action icon, separator or combo box.
enum ToolItem {
    Action(u32, &'static str, Action),
    Sep,
    Compiler,
    Globals,
}

/// Icon groups shown in the toolbar in Dev-C++ order.
const TOOL_GROUPS: [&[(u32, &str, Action)]; 9] = [
    &[
        (1, "New", Action::New),
        (4, "Open", Action::Open),
        (6, "Save", Action::Save),
        (8, "Save All", Action::SaveAll),
        (9, "Close", Action::Close),
        (50, "Close All", Action::CloseAll),
        (10, "Print", Action::Print),
    ],
    &[(13, "Undo", Action::Undo), (14, "Redo", Action::Redo)],
    &[
        (21, "Find", Action::Find),
        (22, "Replace", Action::Replace),
        (44, "Find in Files", Action::FindInFiles),
        (24, "Goto Line", Action::GotoLine),
    ],
    &[
        (25, "Add to Project", Action::AddToProject),
        (26, "Remove from Project", Action::RemoveFromProject),
        (27, "Project Options", Action::ProjectOptions),
    ],
    &[
        (28, "Compile (F9)", Action::Compile),
        (31, "Run (F10)", Action::Run),
        (33, "Compile & Run (F11)", Action::CompileRun),
        (30, "Rebuild All (F12)", Action::Rebuild),
    ],
    &[
        (43, "Compile for Profiling", Action::Profile),
        (47, "Delete Profile Data", Action::DeleteProfile),
    ],
    &[
        (32, "Debug (F5)", Action::Debug),
        (11, "Stop (F6)", Action::Stop),
    ],
    &[],
    &[],
];

impl App {
    /// Draws the icon toolbar, placing actions and combos that do not fit
    /// into a `»` overflow dropdown so nothing wraps or clips.
    pub(crate) fn toolbar(&mut self, ui: &mut egui::Ui, out: &mut Option<Action>) {
        let items = self.toolbar_items();
        let available = ui.available_width();
        let overflow_w = 36.0;
        let widths: Vec<f32> = items.iter().map(tool_item_width).collect();
        let total: f32 = widths.iter().sum();
        let mut visible = items.len();
        if total > available {
            let mut used = 0.0;
            visible = 0;
            for w in &widths {
                if used + *w + overflow_w > available {
                    break;
                }
                used += *w;
                visible += 1;
            }
        }
        ui.horizontal(|ui| {
            for item in &items[..visible] {
                self.draw_tool_item(ui, out, item, false);
            }
            if visible < items.len() {
                ui.menu_button("»", |ui| {
                    for item in &items[visible..] {
                        self.draw_tool_item(ui, out, item, true);
                    }
                })
                .response
                .on_hover_text("More toolbar actions");
            }
        });
    }

    /// Builds the visible toolbar entries from the enabled toolbar groups.
    fn toolbar_items(&self) -> Vec<ToolItem> {
        let mut items = Vec::new();
        for (gi, group) in TOOL_GROUPS.iter().enumerate() {
            if group.is_empty()
                || !self
                    .settings
                    .toolbar_groups
                    .get(gi)
                    .copied()
                    .unwrap_or(true)
            {
                continue;
            }
            for &(icon, hint, action) in group.iter() {
                items.push(ToolItem::Action(icon, hint, action));
            }
            items.push(ToolItem::Sep);
        }
        items.push(ToolItem::Compiler);
        items.push(ToolItem::Globals);
        items
    }

    /// Draws a single toolbar item, compactly or as a labeled overflow entry.
    fn draw_tool_item(
        &mut self,
        ui: &mut egui::Ui,
        out: &mut Option<Action>,
        item: &ToolItem,
        overflow: bool,
    ) {
        match item {
            ToolItem::Action(icon, hint, action) => {
                let clicked = if overflow {
                    ui.add(egui::Button::image_and_text(self.icon(*icon), *hint))
                        .clicked()
                } else {
                    ui.add(egui::ImageButton::new(self.icon(*icon)).frame(false))
                        .on_hover_text(*hint)
                        .clicked()
                };
                if clicked {
                    *out = Some(*action);
                    if overflow {
                        ui.close_menu();
                    }
                }
            }
            ToolItem::Sep => {
                ui.separator();
            }
            ToolItem::Compiler => {
                if overflow {
                    ui.menu_button("Compiler profile", |ui| self.compiler_choices(ui, true));
                } else {
                    self.compiler_combo(ui);
                }
            }
            ToolItem::Globals => {
                if overflow {
                    ui.menu_button("(globals)", |ui| self.globals_choices(ui, true));
                } else {
                    self.globals_combo(ui);
                }
            }
        }
    }

    /// Returns the combo label for a compiler profile index.
    fn profile_label(&self, i: usize) -> String {
        let bits = if i >= 3 { "32-bit" } else { "64-bit" };
        let mode = match i % 3 {
            0 => "Release",
            1 => "Debug",
            _ => "Profiling",
        };
        format!("GCC {} {bits} {mode}", self.version)
    }

    /// Draws the compiler profile combo box.
    fn compiler_combo(&mut self, ui: &mut egui::Ui) {
        let selected = self.profile_label(self.profile);
        egui::ComboBox::from_id_salt("compiler")
            .width(210.0)
            .selected_text(selected)
            .show_ui(ui, |ui| {
                self.compiler_choices(ui, false);
            });
    }

    /// Draws the six compiler profile choices.
    fn compiler_choices(&mut self, ui: &mut egui::Ui, overflow: bool) {
        for i in 0..6 {
            let label = self.profile_label(i);
            if ui.selectable_label(self.profile == i, label).clicked() {
                self.profile = i;
                if overflow {
                    ui.close_menu();
                }
            }
        }
    }

    /// Draws the globals combo box populated from the active document.
    fn globals_combo(&mut self, ui: &mut egui::Ui) {
        egui::ComboBox::from_id_salt("globals")
            .width(200.0)
            .selected_text("(globals)")
            .show_ui(ui, |ui| {
                self.globals_choices(ui, false);
            });
    }

    /// Draws selectable global symbols for the active document.
    fn globals_choices(&mut self, ui: &mut egui::Ui, overflow: bool) {
        let found = self
            .tabs
            .get(self.active)
            .map(|t| symbols::scan(&t.text))
            .unwrap_or_default();
        for s in found {
            if ui.selectable_label(false, &s.name).clicked() {
                self.goto = Some((s.line, 1, 0));
                if overflow {
                    ui.close_menu();
                }
            }
        }
    }
}

/// Returns the approximate horizontal width of a toolbar entry.
fn tool_item_width(item: &ToolItem) -> f32 {
    match item {
        ToolItem::Action(..) => 28.0,
        ToolItem::Sep => 18.0,
        ToolItem::Compiler => 220.0,
        ToolItem::Globals => 210.0,
    }
}
