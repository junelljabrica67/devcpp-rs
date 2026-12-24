//! Action dispatch from menus, toolbar and keyboard shortcuts.

use super::*;

impl App {
    /// Dispatches a user action on the application state.
    pub(crate) fn act(&mut self, ctx: &egui::Context, action: Action) {
        use Action::*;
        match action {
            New => self.new_tab(),
            Open => {
                for f in rfd::FileDialog::new().pick_files().unwrap_or_default() {
                    self.open(f);
                }
            }
            Save => { self.save(self.active, false); }
            SaveAs => { self.save(self.active, true); }
            SaveAll => { self.save_all(); }
            Close => { self.close(self.active); }
            CloseAll => { self.close_all(); }
            Exit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Undo | Redo | SelectAll => {
                let key = match action { Undo => Key::Z, Redo => Key::Y, _ => Key::A };
                self.events.push(egui::Event::Key {
                    key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::COMMAND,
                });
            }
            Cut => self.events.push(egui::Event::Cut),
            Copy => self.events.push(egui::Event::Copy),
            Find => { self.input = self.find.clone(); self.prompt = Some(Prompt::Find); }
            FindNext => self.find_next(),
            GotoLine => { self.input.clear(); self.prompt = Some(Prompt::Goto); }
            Compile => self.compile(ctx, false, false),
            CompileRun => self.compile(ctx, true, false),
            SyntaxCheck => self.compile(ctx, false, true),
            Run => self.run_program(ctx),
            About => self.notice = Some(
                "DevCpp-RS, written in Rust.\nInspired by Dev-C++ 5.11 by Bloodshed Software and Orwell. GPL v2 or later.".into(),
            ),
            other => self.extra(ctx, other),
        }
    }

    /// Dispatches secondary actions not handled by the main action switch.
    pub(crate) fn extra(&mut self, ctx: &egui::Context, action: Action) {
        use Action::*;
        match action {
            NewProject(t) => self.new_project(t),
            OpenProject => {
                if let Some(f) = rfd::FileDialog::new()
                    .add_filter("Dev-C++ project", &["dev"])
                    .pick_file()
                {
                    self.open_project(std::path::absolute(&f).unwrap_or(f));
                }
            }
            CloseProject => {
                self.close_project();
            }
            AddToProject => {
                if let Some(files) = rfd::FileDialog::new().pick_files() {
                    if let Some(p) = &mut self.project {
                        files.iter().for_each(|f| p.add(f));
                    }
                    self.save_project();
                }
            }
            RemoveFromProject => {
                if let (Some(p), Some(i)) = (&mut self.project, self.selected_unit.take()) {
                    p.remove(i);
                    self.save_project();
                }
            }
            ProjectOptions => {
                if let Some(p) = &self.project {
                    self.project_flags = [
                        p.flags("Compiler"),
                        p.flags("CppCompiler"),
                        p.flags("Linker"),
                    ];
                    self.options = Some(Options::Project);
                }
            }
            CompilerOptions => self.options = Some(Options::Compiler),
            EditorOptions => {
                self.options_tab = 0;
                self.options_subtab = 0;
                self.dialog_selection = 0;
                self.options = Some(Options::Editor);
            }
            Rebuild => self.start_build(ctx, false, false, false),
            ProfileAnalysis => self.profile(),
            Profile => self.start_build(ctx, false, false, true),
            DeleteProfile => {
                if let Some(f) = self
                    .program()
                    .and_then(|p| Some(p.parent()?.join("gmon.out")))
                {
                    let _ = std::fs::remove_file(f);
                }
            }
            Clean => {
                if let Some(p) = self.program().filter(|p| p.is_file()) {
                    self.notice = std::fs::remove_file(&p).err().map(|e| e.to_string());
                }
            }
            Debug => {
                if self.debugger.is_some() {
                    self.step("-exec-continue");
                } else if self.job.is_none() {
                    self.debug_start = true;
                    self.start_build(ctx, false, false, false);
                    if self.job.is_none() {
                        self.debug_start = false;
                    }
                }
            }
            NextLine => self.step("-exec-next"),
            StepInto => self.step("-exec-step"),
            StepOut => self.step("-exec-finish"),
            Stop => self.stop_execution(),
            ToggleBreakpoint => {
                if let Some(line) = self.tabs.get(self.active).map(|t| t.cursor.0) {
                    self.toggle_breakpoint(line);
                }
            }
            Replace => {
                self.input = self.find.clone();
                self.prompt = Some(Prompt::Replace);
            }
            FindInFiles => {
                self.input = self.find.clone();
                self.prompt = Some(Prompt::FindFiles);
            }
            Format => self.format_source(),
            Print => self.print(),
            ToggleProject => self.hide_project = !self.hide_project,
            ToggleBottom => self.hide_bottom = !self.hide_bottom,
            ToggleToolbar => self.hide_toolbar = !self.hide_toolbar,
            NextTab => {
                if !self.tabs.is_empty() {
                    self.activate((self.active + 1) % self.tabs.len())
                }
            }
            PreviousTab => {
                if !self.tabs.is_empty() {
                    self.activate((self.active + self.tabs.len() - 1) % self.tabs.len())
                }
            }
            ReplaceInFiles => {
                self.input = self.find.clone();
                self.prompt = Some(Prompt::ReplaceFiles);
            }
            SearchAgainBackwards => self.find_previous(),
            IncrementalSearch => {
                self.incremental = true;
                self.incremental_text = self.find.clone();
                self.incremental_focus = true;
            }
            GotoFunction => {
                self.input.clear();
                self.prompt = Some(Prompt::GotoFunction);
            }
            GotoBreakpoint => self.goto_breakpoint(),
            SyntaxCheckCurrent => self.syntax_check_current(ctx),
            Parameters => {
                self.input = self.settings.parameters.clone();
                self.prompt = Some(Prompt::Parameters);
            }
            ViewMakefile => self.view_makefile(),
            FullScreen => {
                self.fullscreen = !self.fullscreen;
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
            }
            SwapHeaderSource => self.swap_header_source(),
            TodoList => self.scan_todos(),
            ToggleStatusbar => {
                self.settings.show_statusbar = !self.settings.show_statusbar;
                let _ = self.settings.save();
            }
            ToggleToolbarGroup(i) => {
                if let Some(visible) = self.settings.toolbar_groups.get_mut(i) {
                    *visible = !*visible;
                    let _ = self.settings.save();
                }
            }
            SelectTab(i) => {
                if i < self.tabs.len() {
                    self.activate(i);
                }
            }
            OpenRecent(i) => {
                if let Some(path) = self.settings.recent.get(i).cloned() {
                    self.open(PathBuf::from(path));
                }
            }
            ClearHistory => {
                self.settings.recent.clear();
                let _ = self.settings.save();
            }
            Properties => self.show_properties(),
            Help => self.help_text(),
            TipOfDay => self.tip_of_day(),
            Donate => {
                self.notice =
                    Some("DevCpp-RS is free software under the GPL. Thank you for using it.".into())
            }
            SaveProjectAs => self.save_project_as(),
            NewProjectTemplate => {
                self.options_tab = if self.settings.default_cpp_project {
                    0
                } else {
                    1
                };
                self.options = Some(Options::Template);
            }
            NewClass => {
                self.input.clear();
                self.prompt = Some(Prompt::ClassName);
            }
            ImportMsvc => self.import_msvc(),
            ExportMakefile => self.export_makefile(),
            ExportHtml => self.export_html(),
            PrintSetup => self.options = Some(Options::PrintSetup),
            EnvironmentOptions => {
                self.options_tab = 0;
                self.dialog_selection = 0;
                self.options = Some(Options::Environment);
            }
            ConfigureShortcuts => self.options = Some(Options::Shortcuts),
            ConfigureTools => {
                self.dialog_selection = 0;
                self.options = Some(Options::Tools);
            }
            RunTool(i) => self.run_custom_tool(i),
            PackageManager => self.options = Some(Options::Package),
            MoveToOtherView => {
                self.other_view = !self.other_view;
                if self.other_view {
                    self.other_tab = if self.tabs.len() > 1 {
                        Some((self.active + 1) % self.tabs.len())
                    } else {
                        None
                    };
                }
            }
            ToggleFloatingProject => self.floating_project = !self.floating_project,
            ToggleFloatingReport => self.floating_report = !self.floating_report,
            WindowList => {
                self.dialog_selection = 0;
                self.options = Some(Options::List);
            }
            ToggleFold => self.toggle_fold_at_cursor(),
            FoldAll => {
                if let Some(tab) = self.tabs.get_mut(self.active) {
                    crate::ui::editor::fold::collapse_all(
                        &mut tab.collapsed_folds,
                        &tab.text,
                    );
                }
                self.keep_cursor_visible();
            }
            UnfoldAll => {
                if let Some(tab) = self.tabs.get_mut(self.active) {
                    crate::ui::editor::fold::expand_all(&mut tab.collapsed_folds);
                    tab.restore_cursor = true;
                }
            }
            _ => {}
        }
    }

    /// Toggles folding of the block at the caret (or enclosing the caret).
    fn toggle_fold_at_cursor(&mut self) {
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        let line = tab.cursor.0;
        let folds = crate::ui::editor::fold::all_folds(&tab.text);
        let target = folds
            .iter()
            .filter(|f| f.open_line == line)
            .max_by_key(|f| f.close_line)
            .copied()
            .or_else(|| {
                folds
                    .iter()
                    .filter(|f| f.open_line < line && line <= f.close_line)
                    .min_by_key(|f| f.close_line - f.open_line)
                    .copied()
            });
        let Some(fold) = target else {
            return;
        };
        crate::ui::editor::fold::toggle(&mut tab.collapsed_folds, fold.anchor);
        if tab.collapsed_folds.contains(&fold.anchor) && fold.hides(line) {
            let (line, col) = line_col(&tab.text, fold.anchor + 1);
            tab.cursor = (line, col);
        }
        tab.selected = 0;
        self.keep_cursor_visible();
    }

    /// Moves the caret out of any collapsed block and asks the editor to
    /// refresh the stored display cursor on the next frame.
    fn keep_cursor_visible(&mut self) {
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        loop {
            let line = tab.cursor.0;
            let folds = crate::ui::editor::fold::all_folds(&tab.text);
            let hiding = folds
                .iter()
                .filter(|f| tab.collapsed_folds.contains(&f.anchor) && f.hides(line))
                .min_by_key(|f| f.open_line)
                .copied();
            let Some(fold) = hiding else {
                break;
            };
            let (line, col) = line_col(&tab.text, fold.anchor + 1);
            tab.cursor = (line, col);
            tab.selected = 0;
        }
        tab.restore_cursor = true;
    }
}
