//! Top menu bar with Dev-C++ 5.11 menus and an overflow dropdown.

use crate::app::*;
use crate::ui::helpers::*;
use eframe::egui::{self};

/// Top-level menu labels in Dev-C++ order.
const MENU_TITLES: [&str; 10] = [
    "File", "Edit", "Search", "View", "Project", "Execute", "Tools", "AStyle", "Window", "Help",
];

impl App {
    /// Draws the main menu bar, moving trailing menus into a `»` overflow menu
    /// whenever the available width is too narrow for all labels.
    pub(crate) fn menus(&self, ui: &mut egui::Ui, out: &mut Option<Action>) {
        let spacing = ui.spacing().item_spacing.x;
        let font = egui::TextStyle::Button.resolve(ui.style());
        let pad = ui.spacing().button_padding.x * 2.0 + 16.0;
        let widths: Vec<f32> = MENU_TITLES
            .iter()
            .map(|title| {
                let w = ui.fonts(|f| {
                    f.layout_no_wrap((*title).to_string(), font.clone(), egui::Color32::WHITE)
                        .size()
                        .x
                });
                w + pad + spacing
            })
            .collect();
        let available = ui.available_width();
        let total: f32 = widths.iter().sum();
        let overflow_w = 38.0;
        let mut visible = MENU_TITLES.len();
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
            for (i, title) in MENU_TITLES.iter().take(visible).enumerate() {
                ui.menu_button(*title, |ui| self.menu_contents(ui, out, i));
            }
            if visible < MENU_TITLES.len() {
                ui.menu_button("»", |ui| {
                    for (offset, title) in MENU_TITLES.iter().skip(visible).enumerate() {
                        let i = visible + offset;
                        ui.menu_button(*title, |ui| self.menu_contents(ui, out, i));
                    }
                })
                .response
                .on_hover_text("More menus");
            }
        });
    }

    /// Draws the contents of one top-level menu by index.
    fn menu_contents(&self, ui: &mut egui::Ui, out: &mut Option<Action>, index: usize) {
        match index {
            0 => self.file_menu(ui, out),
            1 => self.edit_menu(ui, out),
            2 => self.search_menu(ui, out),
            3 => self.view_menu(ui, out),
            4 => self.project_menu(ui, out),
            5 => self.execute_menu(ui, out),
            6 => self.tools_menu(ui, out),
            7 => self.astey_menu(ui, out),
            8 => self.window_menu(ui, out),
            9 => self.help_menu(ui, out),
            _ => {}
        }
    }

    /// Draws the File menu contents.
    fn file_menu(&self, ui: &mut egui::Ui, out: &mut Option<Action>) {
        use Action::*;
        ui.menu_button("New", |ui| {
            menu_item(ui, out, "Source File", "Ctrl+N", New);
            menu_item(ui, out, "Project...", "Ctrl+Shift+N", NewProject(0));
            menu_item(ui, out, "Project Template...", "", NewProjectTemplate);
            menu_item(ui, out, "Class...", "", NewClass);
            ui.separator();
            menu_item(ui, out, "C Project...", "", NewProject(1));
            menu_item(ui, out, "Empty Project...", "", NewProject(2));
            menu_item(ui, out, "Static Library...", "", NewProject(3));
            menu_item(ui, out, "Shared Library...", "", NewProject(4));
        });
        menu_item(ui, out, "Open...", "Ctrl+O", Open);
        menu_item(ui, out, "Open Project...", "", OpenProject);
        ui.menu_button("Recent Files", |ui| {
            if self.settings.recent.is_empty() {
                ui.weak("No recent files");
            }
            let limit = self.settings.recent_limit.clamp(1, 50) as usize;
            for (i, path) in self.settings.recent.iter().take(limit).enumerate() {
                let label = std::path::Path::new(path)
                    .file_name()
                    .map_or_else(|| path.clone(), |n| n.to_string_lossy().into_owned());
                if ui.button(label).on_hover_text(path).clicked() {
                    *out = Some(OpenRecent(i));
                    ui.close_menu();
                }
            }
            if !self.settings.recent.is_empty() {
                ui.separator();
                menu_item(ui, out, "Clear History", "", ClearHistory);
            }
        });
        ui.separator();
        menu_item(ui, out, "Save", "Ctrl+S", Save);
        menu_item(ui, out, "Save As...", "", SaveAs);
        menu_item(ui, out, "Save All", "Ctrl+Shift+S", SaveAll);
        menu_item(ui, out, "Save Project As...", "", SaveProjectAs);
        menu_item(ui, out, "Close", "Ctrl+W", Close);
        menu_item(ui, out, "Close Project", "", CloseProject);
        menu_item(ui, out, "Close All", "Ctrl+Shift+W", CloseAll);
        ui.separator();
        menu_item(ui, out, "Properties...", "", Properties);
        ui.menu_button("Import", |ui| {
            menu_item(ui, out, "from MS Visual C++ project...", "", ImportMsvc);
        });
        ui.menu_button("Export", |ui| {
            menu_item(ui, out, "Current File to HTML...", "", ExportHtml);
            menu_item(ui, out, "Project Makefile...", "", ExportMakefile);
        });
        ui.separator();
        menu_item(ui, out, "Print...", "Ctrl+P", Print);
        menu_item(ui, out, "Print Setup...", "", PrintSetup);
        ui.separator();
        if !self.settings.recent.is_empty() {
            menu_item(ui, out, "Clear History", "", ClearHistory);
            ui.separator();
        }
        menu_item(ui, out, "Exit", "Alt+F4", Exit);
    }

    /// Draws the Edit menu contents.
    fn edit_menu(&self, ui: &mut egui::Ui, out: &mut Option<Action>) {
        use Action::*;
        menu_item(ui, out, "Undo", "Ctrl+Z", Undo);
        menu_item(ui, out, "Redo", "Ctrl+Y", Redo);
        ui.separator();
        menu_item(ui, out, "Cut", "Ctrl+X", Cut);
        menu_item(ui, out, "Copy", "Ctrl+C", Copy);
        menu_item(ui, out, "Select All", "Ctrl+A", SelectAll);
        ui.separator();
        menu_item(ui, out, "Toggle Fold", "Ctrl+Shift+[", ToggleFold);
        menu_item(ui, out, "Fold All", "Ctrl+Shift+0", FoldAll);
        menu_item(ui, out, "Unfold All", "Ctrl+Shift+9", UnfoldAll);
    }

    /// Draws the Search menu contents.
    fn search_menu(&self, ui: &mut egui::Ui, out: &mut Option<Action>) {
        use Action::*;
        menu_item(ui, out, "Find...", "Ctrl+F", Find);
        menu_item(ui, out, "Find in Files...", "Ctrl+Shift+F", FindInFiles);
        menu_item(ui, out, "Replace...", "Ctrl+R", Replace);
        menu_item(
            ui,
            out,
            "Replace in Files...",
            "Ctrl+Shift+R",
            ReplaceInFiles,
        );
        ui.separator();
        menu_item(ui, out, "Search Again", "F3", FindNext);
        menu_item(
            ui,
            out,
            "Search Again Backwards",
            "Shift+F3",
            SearchAgainBackwards,
        );
        ui.separator();
        menu_item(ui, out, "Incremental Search", "Ctrl+I", IncrementalSearch);
        ui.separator();
        menu_item(ui, out, "Goto Function...", "Ctrl+Shift+G", GotoFunction);
        menu_item(ui, out, "Goto Line...", "Ctrl+G", GotoLine);
    }

    /// Draws the View menu contents.
    fn view_menu(&self, ui: &mut egui::Ui, out: &mut Option<Action>) {
        use Action::*;
        let mut browser = !self.hide_project;
        if ui.checkbox(&mut browser, "Project/Class Browser").changed() {
            *out = Some(ToggleProject);
        }
        let mut status = self.settings.show_statusbar;
        if ui.checkbox(&mut status, "Statusbar").changed() {
            *out = Some(ToggleStatusbar);
        }
        ui.menu_button("Toolbars", |ui| {
            for (i, name) in [
                "Main",
                "Edit",
                "Search",
                "Project",
                "Compile & Run",
                "Compilers",
                "Debug",
                "Insert",
                "Classes",
            ]
            .iter()
            .enumerate()
            {
                let mut visible = self.settings.toolbar_groups.get(i).copied().unwrap_or(true);
                if ui.checkbox(&mut visible, *name).changed() {
                    *out = Some(ToggleToolbarGroup(i));
                }
            }
        });
        if ui
            .button(if self.hide_toolbar {
                "Show Toolbar"
            } else {
                "Hide Toolbar"
            })
            .clicked()
        {
            *out = Some(ToggleToolbar);
            ui.close_menu();
        }
        ui.separator();
        menu_item(ui, out, "Bottom Panel", "", ToggleBottom);
        menu_item(ui, out, "TODO List", "", TodoList);
        menu_item(ui, out, "Move To Other View", "Ctrl+M", MoveToOtherView);
        menu_item(ui, out, "Swap Header/Source", "Ctrl+Q", SwapHeaderSource);
        ui.separator();
        let mut floating_project = self.floating_project;
        if ui
            .checkbox(&mut floating_project, "Floating Project Manager")
            .changed()
        {
            *out = Some(ToggleFloatingProject);
        }
        let mut floating_report = self.floating_report;
        if ui
            .checkbox(&mut floating_report, "Floating Report Window")
            .changed()
        {
            *out = Some(ToggleFloatingReport);
        }
    }

    /// Draws the Project menu contents.
    fn project_menu(&self, ui: &mut egui::Ui, out: &mut Option<Action>) {
        use Action::*;
        menu_item(ui, out, "Add to Project...", "", AddToProject);
        menu_item(ui, out, "Remove from Project", "", RemoveFromProject);
        ui.separator();
        menu_item(ui, out, "Project Options...", "", ProjectOptions);
    }

    /// Draws the Execute menu contents.
    fn execute_menu(&self, ui: &mut egui::Ui, out: &mut Option<Action>) {
        use Action::*;
        menu_item(ui, out, "Compile", "F9", Compile);
        menu_item(ui, out, "Run", "F10", Run);
        menu_item(ui, out, "Compile & Run", "F11", CompileRun);
        menu_item(ui, out, "Rebuild All", "F12", Rebuild);
        ui.separator();
        menu_item(ui, out, "Syntax Check", "", SyntaxCheck);
        menu_item(
            ui,
            out,
            "Syntax Check Current File",
            "Ctrl+F9",
            SyntaxCheckCurrent,
        );
        menu_item(ui, out, "Parameters...", "", Parameters);
        menu_item(ui, out, "View Makefile", "", ViewMakefile);
        ui.separator();
        menu_item(ui, out, "Clean", "", Clean);
        menu_item(ui, out, "Profile Analysis", "", ProfileAnalysis);
        menu_item(ui, out, "Delete Profiling Information", "", DeleteProfile);
        ui.separator();
        menu_item(ui, out, "Goto Breakpoint", "F2", GotoBreakpoint);
        menu_item(ui, out, "Toggle Breakpoint", "F4", ToggleBreakpoint);
        menu_item(ui, out, "Debug / Continue", "F5", Debug);
        menu_item(ui, out, "Stop Execution", "F6", Stop);
        menu_item(ui, out, "Next Line", "F7", NextLine);
        menu_item(ui, out, "Step Into", "F8", StepInto);
        menu_item(ui, out, "Step Out", "", StepOut);
        ui.separator();
        menu_item(ui, out, "Compile for Profiling", "", Action::Profile);
    }

    /// Draws the Tools menu contents.
    fn tools_menu(&self, ui: &mut egui::Ui, out: &mut Option<Action>) {
        use Action::*;
        menu_item(ui, out, "Compiler Options...", "", CompilerOptions);
        menu_item(ui, out, "Environment Options...", "", EnvironmentOptions);
        menu_item(ui, out, "Editor Options...", "", EditorOptions);
        ui.separator();
        menu_item(ui, out, "Configure Shortcuts...", "", ConfigureShortcuts);
        menu_item(ui, out, "Configure Tools...", "", ConfigureTools);
        if !self.settings.custom_tools.is_empty() {
            ui.separator();
            for (i, t) in self.settings.custom_tools.iter().enumerate() {
                let label = if t.name.trim().is_empty() {
                    format!("Tool {}", i + 1)
                } else {
                    t.name.clone()
                };
                menu_item(ui, out, &label, "", RunTool(i));
            }
        }
        ui.separator();
        menu_item(ui, out, "Package Manager", "", PackageManager);
    }

    /// Draws the AStyle menu contents.
    fn astey_menu(&self, ui: &mut egui::Ui, out: &mut Option<Action>) {
        use Action::*;
        menu_item(ui, out, "Format Current File", "Ctrl+Shift+A", Format);
    }

    /// Draws the Window menu contents.
    fn window_menu(&self, ui: &mut egui::Ui, out: &mut Option<Action>) {
        use Action::*;
        menu_item(ui, out, "Close All", "Ctrl+Shift+W", CloseAll);
        menu_item(ui, out, "Full Screen Mode", "Ctrl+F11", FullScreen);
        ui.separator();
        menu_item(ui, out, "Next", "Ctrl+Tab", NextTab);
        menu_item(ui, out, "Previous", "Ctrl+Shift+Tab", PreviousTab);
        ui.separator();
        for (i, tab) in self.tabs.iter().enumerate() {
            let label = format!("{}{}", if i == self.active { "● " } else { "  " }, tab.name);
            if ui.selectable_label(i == self.active, label).clicked() {
                *out = Some(SelectTab(i));
                ui.close_menu();
            }
        }
        ui.separator();
        menu_item(ui, out, "List...", "", WindowList);
    }

    /// Draws the Help menu contents.
    fn help_menu(&self, ui: &mut egui::Ui, out: &mut Option<Action>) {
        use Action::*;
        menu_item(ui, out, "Help on DevCpp-RS", "F1", Help);
        menu_item(ui, out, "Tip Of The Day...", "", TipOfDay);
        menu_item(ui, out, "About DevCpp-RS...", "", About);
        menu_item(ui, out, "Donate :)", "", Donate);
    }
}
