//! Project files, layouts, opening, saving and shutdown handling.

use super::*;
use crate::project;

const HELLO_CPP: &str =
    "#include <iostream>\n\nint main(int argc, char** argv) {\n\t\n\treturn 0;\n}\n";
const HELLO_C: &str =
    "#include <stdio.h>\n\nint main(int argc, char *argv[]) {\n\t\n\treturn 0;\n}\n";

impl App {
    /// Returns the path of the active tab when saved.
    pub(crate) fn current_path(&self) -> Option<PathBuf> {
        self.tabs.get(self.active).and_then(|t| t.path.clone())
    }

    /// Finds the project unit index for a file path.
    pub(crate) fn project_unit_index(&self, path: &std::path::Path) -> Option<usize> {
        self.project.as_ref().and_then(|p| p.unit_index_of(path))
    }

    /// TProject.Modified is true if the project file or any open unit is modified.
    pub(crate) fn project_modified(&self) -> bool {
        let Some(p) = &self.project else { return false };
        if p.is_modified() {
            return true;
        }
        let files = p.files();
        self.tabs
            .iter()
            .any(|t| t.modified() && t.path.as_ref().is_some_and(|path| files.contains(path)))
    }

    /// Persists a project unit layout snapshot.
    pub(crate) fn save_project_unit_layout(&mut self, index: usize) {
        let Some(files) = self.project.as_ref().map(Project::files) else {
            return;
        };
        let Some(file) = files.get(index) else { return };
        let Some(tab) = self.tabs.iter().find(|t| t.path.as_ref() == Some(file)) else {
            return;
        };
        let layout = project::UnitLayout {
            cursor_row: tab.cursor.0.max(1),
            cursor_col: tab.cursor.1.max(1),
            top_line: tab.top_line.max(1),
            left_char: tab.left_char.max(1),
        };
        let result = self
            .project
            .as_ref()
            .map(|p| p.save_unit_layout(index, layout));
        if let Some(Err(e)) = result {
            self.notice = Some(format!("Cannot save the project layout: {e}"));
        }
    }

    /// TProject.SaveLayout: open project units in tab order, focused unit and
    /// each open unit's cursor/scroll position.
    pub(crate) fn save_project_layout(&mut self) {
        let Some(p) = &self.project else { return };
        let files = p.files();
        let mut order = Vec::new();
        let mut units = std::collections::HashMap::new();
        let mut focused = None;
        for (tab_index, tab) in self.tabs.iter().enumerate() {
            let Some(index) = tab
                .path
                .as_ref()
                .and_then(|path| files.iter().position(|f| f == path))
            else {
                continue;
            };
            order.push(index);
            units.insert(
                index,
                project::UnitLayout {
                    cursor_row: tab.cursor.0.max(1),
                    cursor_col: tab.cursor.1.max(1),
                    top_line: tab.top_line.max(1),
                    left_char: tab.left_char.max(1),
                },
            );
            if tab_index == self.active {
                focused = Some(index);
            }
        }
        if let Err(e) = p.save_layout(&order, focused, &units) {
            self.notice = Some(format!("Cannot save the project layout: {e}"));
        }
    }

    /// TProject.SaveAll: save modified units, project file and layout.
    pub(crate) fn save_project_all(&mut self) -> bool {
        let Some(files) = self.project.as_ref().map(Project::files) else {
            return false;
        };
        for i in 0..self.tabs.len() {
            let is_unit = self
                .tabs
                .get(i)
                .and_then(|t| t.path.as_ref())
                .is_some_and(|path| files.contains(path));
            let modified = self.tabs.get(i).is_some_and(|t| t.modified());
            if is_unit && modified && !self.save(i, false) {
                return false;
            }
        }
        if let Some(p) = &mut self.project {
            if let Err(e) = p.save() {
                self.notice = Some(format!("Cannot save the project: {e}"));
                return false;
            }
        }
        self.save_project_layout();
        if let Some(p) = &mut self.project {
            p.set_modified(false);
        }
        true
    }

    /// TMainForm.actSaveAllExecute: project SaveAll first, then modified
    /// editors outside the project.
    pub(crate) fn save_all(&mut self) -> bool {
        if self.project.is_some() {
            if !self.save_project_all() {
                return false;
            }
            let files = self
                .project
                .as_ref()
                .map(Project::files)
                .unwrap_or_default();
            for i in 0..self.tabs.len() {
                let is_unit = self
                    .tabs
                    .get(i)
                    .and_then(|t| t.path.as_ref())
                    .is_some_and(|path| files.contains(path));
                if !is_unit
                    && self.tabs.get(i).is_some_and(|t| t.modified())
                    && !self.save(i, false)
                {
                    return false;
                }
            }
            return true;
        }
        for i in 0..self.tabs.len() {
            if self.tabs.get(i).is_some_and(|t| t.modified()) && !self.save(i, false) {
                return false;
            }
        }
        true
    }

    /// TMainForm.actCloseProjectExecute. Returns false only when the user
    /// cancels closing the project.
    pub(crate) fn close_project(&mut self) -> bool {
        let answer = self.pending_answer.take();
        let mut question = None;
        let closed = self.close_project_with(|name| match answer {
            Some(a) => a,
            None => {
                question = Some(format!("Save changes to project {}?", name));
                rfd::MessageDialogResult::Cancel
            }
        });
        if let Some(text) = question {
            self.ask_unanswered(text, true, Resume::CloseProject);
        }
        closed
    }

    /// Asks a Yes / No / Cancel question inside the window. Returns the answer
    /// once the user has given it; until then it returns `None` and the caller
    /// must stop (the action is resumed after the answer).
    pub(crate) fn ask(
        &mut self,
        text: String,
        cancel: bool,
        default_flow: Resume,
    ) -> Option<rfd::MessageDialogResult> {
        if let Some(answer) = self.pending_answer.take() {
            return Some(answer);
        }
        self.ask_unanswered(text, cancel, default_flow);
        None
    }

    /// Shows the question unless one is already waiting.
    fn ask_unanswered(&mut self, text: String, cancel: bool, default_flow: Resume) {
        if self.confirm.is_none() {
            let resume = self.flow.clone().unwrap_or(default_flow);
            self.completion = None;
            self.confirm = Some(Confirm { text, cancel, resume });
        }
    }

    /// Runs `f` as part of `flow`, unless a larger operation already owns it.
    pub(crate) fn with_flow<R>(&mut self, flow: Resume, f: impl FnOnce(&mut Self) -> R) -> R {
        let owner = self.flow.is_none();
        if owner {
            self.flow = Some(flow);
        }
        let result = f(self);
        if owner {
            self.flow = None;
        }
        result
    }

    /// Continues the operation that was waiting for an answer.
    pub(crate) fn resume(&mut self, ctx: &egui::Context, resume: Resume) {
        match resume {
            Resume::CloseTab(id) => {
                if let Some(i) = self.tabs.iter().position(|t| t.id == id) {
                    self.close(i);
                    self.completion = None;
                    self.completion_suppress = None;
                    self.completion_due = None;
                    self.goto = None;
                }
            }
            Resume::CloseAll => {
                self.close_all();
            }
            Resume::CloseProject => {
                self.close_project();
            }
            Resume::OpenProject(path) => self.open_project(path),
            Resume::OpenProjectConfirmed(path) => self.open_project_confirmed(path),
            Resume::Quit => {
                // The answer stays pending: the close request that follows
                // runs the shutdown again and uses it.
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            }
        }
        self.pending_answer = None;
    }

    /// Closes the current project after confirming unsaved changes.
    pub(crate) fn close_project_with(
        &mut self,
        prompt: impl FnOnce(&str) -> rfd::MessageDialogResult,
    ) -> bool {
        if self.project.is_none() {
            return true;
        }
        // Stop executing/debugging before asking about saving.
        self.stop_execution();

        if self.project_modified() {
            let name = self
                .project
                .as_ref()
                .map(|p| match p.get("Project", "Name") {
                    Some(n) if !n.is_empty() => n.to_string(),
                    _ => p.path.display().to_string(),
                })
                .unwrap_or_default();
            match prompt(&name) {
                rfd::MessageDialogResult::Yes => {
                    if !self.save_project_all() {
                        return false;
                    }
                }
                rfd::MessageDialogResult::No => {
                    if let Some(p) = &mut self.project {
                        p.set_modified(false);
                    }
                    self.save_project_layout();
                }
                _ => {
                    self.save_project_layout();
                    return false;
                }
            }
        } else {
            self.save_project_layout();
        }

        let Some(project) = self.project.as_ref() else {
            return true;
        };
        let project_path = project.path.clone();
        let files = project.files();
        self.add_project_history(&project_path);

        let is_unit_tab = |tab: &Tab| tab.path.as_ref().is_some_and(|p| files.contains(p));
        let active_is_unit = self.tabs.get(self.active).is_some_and(is_unit_tab);
        let lineage = self
            .tabs
            .get(self.active)
            .map(|t| t.previous_editors.clone())
            .unwrap_or_default();
        let fallback_active = if active_is_unit {
            lineage
                .iter()
                .rev()
                .find_map(|id| {
                    self.tabs
                        .iter()
                        .find(|t| t.id == *id && !is_unit_tab(t))
                        .map(|t| t.id)
                })
                .or_else(|| self.tabs.iter().find(|t| !is_unit_tab(t)).map(|t| t.id))
        } else {
            self.tabs.get(self.active).map(|t| t.id)
        };
        // Freeing the project force-closes its editors without further prompts.
        self.tabs.retain(|t| !is_unit_tab(t));
        if self.tabs.is_empty() {
            self.active = 0;
        } else if let Some(id) = fallback_active {
            self.active = self.tabs.iter().position(|t| t.id == id).unwrap_or(0);
        } else {
            self.active = self.active.min(self.tabs.len() - 1);
        }

        self.project = None;
        self.selected_unit = None;
        self.project_flags = Default::default();
        self.messages.clear();
        self.completion = None;
        self.completion_suppress = None;
        self.goto = None;
        true
    }

    /// Closes projects and modified files before application exit.
    pub(crate) fn shutdown(&mut self) -> bool {
        self.with_flow(Resume::Quit, |s| s.shutdown_with(|s| s.close_project()))
    }

    /// Original FormClose order: close project first, abort if it stays open,
    /// then close all editors, abort if any remain.
    pub(crate) fn shutdown_with(&mut self, close_project: impl FnOnce(&mut Self) -> bool) -> bool {
        if self.project.is_some() && !close_project(self) {
            return false;
        }
        if self.project.is_some() {
            return false;
        }
        if !self.close_all() {
            return false;
        }
        if !self.tabs.is_empty() {
            return false;
        }
        self.stop_activity();
        true
    }

    /// The devData portion of SaveOptions.
    pub(crate) fn persist_ui_context(&mut self, ctx: &egui::Context) {
        self.settings.left_active_page = self.left_page.min(2);
        self.settings.show_left_pages = !self.hide_project;
        self.settings.project_float = self.floating_project;
        self.settings.message_float = self.floating_report;
        self.settings.project_width = self.settings.project_width.clamp(80.0, 800.0);
        self.settings.output_height = self.settings.output_height.clamp(40.0, 1200.0);
        if let Some(rect) = ctx.input(|i| i.viewport().inner_rect.or(i.viewport().outer_rect)) {
            self.settings.window_rect = [rect.min.x, rect.min.y, rect.width(), rect.height()];
        }
    }

    /// Opens a project unit and restores its saved cursor/scroll position.
    pub(crate) fn open_project_unit(&mut self, index: usize, path: PathBuf) {
        if let Some(i) = self
            .tabs
            .iter()
            .position(|t| t.path.as_ref() == Some(&path))
        {
            self.activate(i);
            self.apply_unit_layout(index);
        } else {
            self.open(path);
        }
    }

    /// Loads and opens a Dev-C++ project file.
    pub(crate) fn open_project(&mut self, path: PathBuf) {
        let path = std::path::absolute(&path).unwrap_or(path);
        if let Some(existing) = &self.project {
            let s2 = match existing.get("Project", "Name") {
                Some(n) if !n.is_empty() => n.to_string(),
                _ => existing.path.display().to_string(),
            };
            let question = format!("Close the current project {}?", s2);
            let answer = self.ask(question, false, Resume::OpenProject(path.clone()));
            if answer != Some(rfd::MessageDialogResult::Yes) {
                return;
            }
        }
        self.open_project_confirmed(path);
    }

    /// Opens a project after the current one was confirmed closed.
    pub(crate) fn open_project_confirmed(&mut self, path: PathBuf) {
        if self.project.is_some() {
            let closed = self.with_flow(Resume::OpenProjectConfirmed(path.clone()), |s| {
                s.close_project()
            });
            if !closed {
                return;
            }
        }
        match Project::load(path.clone()) {
            Ok(mut p) => {
                let missing = p.missing_files();
                if !missing.is_empty() {
                    p.set_modified(true);
                    let text = missing
                        .iter()
                        .map(|f| format!("Cannot find file: {}", f.display()))
                        .collect::<Vec<_>>()
                        .join("\n");
                    self.notice = Some(text);
                }
                self.forget_history(&path);
                let files = p.files();
                self.project = Some(p);
                self.selected_unit = None;
                self.left_page = 0;
                // Opening a project ensures the project manager is visible.
                self.hide_project = false;

                let mode = self.settings.project_auto_open;
                match mode {
                    0 => {
                        // All files (missing units are skipped, as in TProject.Open).
                        for (index, f) in files.iter().enumerate() {
                            if f.is_file() {
                                self.open_project_unit(index, f.clone());
                            }
                        }
                        if let Some(first) = files.iter().find(|f| f.is_file()) {
                            if let Some(i) = self
                                .tabs
                                .iter()
                                .position(|t| t.path.as_ref() == Some(first))
                            {
                                self.activate(i);
                            }
                        }
                    }
                    1 => {
                        // Only first file
                        if let Some((index, first)) =
                            files.iter().enumerate().find(|(_, f)| f.is_file())
                        {
                            self.open_project_unit(index, first.clone());
                        }
                    }
                    2 => {
                        // LoadLayout: reopen the units that were open at the previous close.
                        let layout = self
                            .project
                            .as_ref()
                            .map(Project::load_layout)
                            .unwrap_or_default();
                        for index in layout.order {
                            if let Some(f) = files.get(index).filter(|f| f.is_file()) {
                                self.open_project_unit(index, f.clone());
                            }
                        }
                        if let Some(focused) = layout.focused.and_then(|i| files.get(i)) {
                            if let Some(i) = self
                                .tabs
                                .iter()
                                .position(|t| t.path.as_ref() == Some(focused))
                            {
                                self.activate(i);
                            }
                        }
                    }
                    _ => {} // None
                }
            }
            Err(e) => self.notice = Some(format!("Cannot open the project: {e}")),
        }
    }

    /// Saves the active project when present.
    pub(crate) fn save_project(&mut self) {
        if let Some(p) = &mut self.project {
            if let Err(e) = p.save() {
                self.notice = Some(format!("Cannot save the project: {e}"));
            }
        }
    }

    /// 0: C++ console, 1: C console, 2: empty, 3: static library, 4: shared library
    pub(crate) fn new_project(&mut self, template: usize) {
        let Some(mut path) = rfd::FileDialog::new()
            .set_file_name("Project1.dev")
            .add_filter("Dev-C++ project", &["dev"])
            .save_file()
        else {
            return;
        };
        path.set_extension("dev");
        let name = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let kind = match template {
            3 => Kind::StaticLib,
            4 => Kind::SharedLib,
            _ => Kind::Executable,
        };
        let mut project = Project::new(path.clone(), &name, kind, template != 1);
        if template < 2 {
            let main = project
                .dir()
                .join(if template == 0 { "main.cpp" } else { "main.c" });
            // never replace a file that is already there
            let text = if template == 0 { HELLO_CPP } else { HELLO_C };
            if !main.exists() {
                if let Err(e) = std::fs::write(&main, text) {
                    self.notice = Some(format!("Cannot create {}: {e}", main.display()));
                    return;
                }
            }
            project.add(&main);
        }
        if let Err(e) = project.save() {
            self.notice = Some(format!("Cannot save the project: {e}"));
            return;
        }
        self.open_project(path);
    }
}
