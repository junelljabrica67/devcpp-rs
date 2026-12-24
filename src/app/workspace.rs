//! File and tab workspace operations: opening, saving, closing and finding.

use super::*;

use crate::editops;

impl App {
    /// Adds a new editor tab with the supplied path and text.
    pub(crate) fn add_tab(&mut self, path: Option<PathBuf>, name: String, text: String) {
        // Original TEditor.Create copies the active editor's PreviousEditors
        // list and appends the active editor.
        let mut previous_editors = self
            .tabs
            .get(self.active)
            .map(|current| {
                let mut list = current.previous_editors.clone();
                list.push(current.id);
                list
            })
            .unwrap_or_default();
        if previous_editors.len() > 256 {
            previous_editors.drain(..previous_editors.len() - 256);
        }
        self.next_id += 1;
        self.tabs.push(Tab {
            id: self.next_id,
            path,
            name,
            saved: text.clone(),
            text,
            cursor: (1, 1),
            selected: 0,
            top_line: 1,
            left_char: 1,
            restore_cursor: false,
            restore_scroll: false,
            breakpoints: BTreeSet::new(),
            collapsed_folds: BTreeSet::new(),
            previous_editors,
        });
        self.active = self.tabs.len() - 1;
        self.completion = None;
        self.completion_due = None;
    }

    /// Opens a new untitled editor tab.
    pub(crate) fn new_tab(&mut self) {
        self.untitled += 1;
        let text = self.settings.default_source.clone();
        self.add_tab(None, format!("Untitled{}", self.untitled), text);
    }

    /// Activates the editor tab at the given index.
    pub(crate) fn activate(&mut self, i: usize) {
        if i >= self.tabs.len() {
            return;
        }
        // Original TEditor.Activate only switches the active page; it does not
        // alter any editor's PreviousEditors history.
        self.active = i;
        self.completion = None;
        self.completion_suppress = None;
        self.completion_due = None;
    }

    /// Returns true when a path refers to a Dev-C++ project file.
    pub(crate) fn is_project_path(path: &std::path::Path) -> bool {
        path.extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("dev"))
    }

    /// Removes a path from recent project and file history.
    pub(crate) fn forget_history(&mut self, path: &std::path::Path) {
        let text = path.display().to_string();
        self.settings.recent.retain(|p| p != &text);
    }

    /// Adds a path to recent history respecting project ordering.
    pub(crate) fn push_history(&mut self, path: &std::path::Path, is_project: bool) {
        if !path.exists() {
            return;
        }
        insert_history(
            &mut self.settings.recent,
            &path.display().to_string(),
            is_project,
        );
    }

    /// Records a file in recent file history.
    pub(crate) fn add_file_history(&mut self, path: &std::path::Path) {
        self.push_history(path, false);
    }

    /// Records a project in recent project history.
    pub(crate) fn add_project_history(&mut self, path: &std::path::Path) {
        self.push_history(path, true);
    }

    /// Restores cursor and scroll state from a project layout.
    pub(crate) fn apply_unit_layout(&mut self, index: usize) {
        let Some(layout) = self
            .project
            .as_ref()
            .and_then(|p| p.load_layout().units.get(&index).copied())
        else {
            return;
        };
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        tab.cursor = (layout.cursor_row.max(1), layout.cursor_col.max(1));
        tab.top_line = layout.top_line.max(1);
        tab.left_char = layout.left_char.max(1);
        tab.selected = 0;
        tab.restore_cursor = true;
        tab.restore_scroll = true;
    }

    /// Opens a source file in a tab or focuses it if already open.
    pub(crate) fn open(&mut self, path: PathBuf) {
        let path = std::path::absolute(&path).unwrap_or(path);
        if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("dev"))
        {
            self.open_project(path);
            return;
        }
        if let Some(i) = self
            .tabs
            .iter()
            .position(|t| t.path.as_ref() == Some(&path))
        {
            self.activate(i);
            return;
        }
        if self.settings.create_backups && path.is_file() {
            let mut backup = path.as_os_str().to_os_string();
            backup.push(".bak");
            let _ = std::fs::copy(&path, PathBuf::from(backup));
        }
        // Refuse non-UTF-8 files: saving a lossy copy would destroy the original.
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                let unit_index = self.project_unit_index(&path);
                let name = path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                self.add_tab(Some(path.clone()), name, text);
                if let Some(index) = unit_index {
                    self.apply_unit_layout(index);
                } else {
                    self.forget_history(&path);
                }
            }
            Err(e) => self.notice = Some(format!("Cannot open {}: {e}", path.display())),
        }
    }

    /// Saves the project to its current path.
    pub(crate) fn save(&mut self, i: usize, ask: bool) -> bool {
        let trim = self.settings.trim_trailing;
        let start_dir = PathBuf::from(&self.settings.user_dir);
        let Some(tab) = self.tabs.get_mut(i) else {
            return false;
        };
        let path = match (&tab.path, ask) {
            (Some(p), false) => p.clone(),
            _ => {
                let mut dialog = rfd::FileDialog::new().set_file_name(if tab.path.is_some() {
                    tab.name.clone()
                } else {
                    format!("{}.cpp", tab.name)
                });
                if !start_dir.as_os_str().is_empty() && start_dir.is_dir() {
                    dialog = dialog.set_directory(&start_dir);
                }
                let chosen = dialog.save_file();
                let Some(p) = chosen else { return false };
                p
            }
        };
        if trim {
            let before = tab.text.clone();
            tab.text = editops::trim_trailing(&tab.text);
            crate::ui::editor::fold::remap_after_change(
                &mut tab.collapsed_folds,
                &before,
                &tab.text,
            );
        }
        if let Err(e) = std::fs::write(&path, &tab.text) {
            self.notice = Some(format!("Cannot save {}: {e}", path.display()));
            return false;
        }
        tab.name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        tab.saved = tab.text.clone();
        tab.path = Some(path);
        true
    }

    /// Closes an editor tab after handling unsaved modifications.
    pub(crate) fn close(&mut self, i: usize) -> bool {
        let Some(tab) = self.tabs.get(i) else {
            return true;
        };
        // Original TEditorList.CloseEditor only prompts when non-empty text is modified.
        if tab.modified() && !tab.text.is_empty() {
            let (question, id) = (format!("Save changes to {}?", tab.name), tab.id);
            match self.ask(question, true, Resume::CloseTab(id)) {
                Some(rfd::MessageDialogResult::Yes) if self.save(i, false) => {}
                Some(rfd::MessageDialogResult::No) => {}
                _ => return false,
            }
        }
        let Some(tab) = self.tabs.get(i) else {
            return true;
        };
        let path = tab.path.clone();
        let active_id = self.tabs.get(self.active).map(|t| t.id);
        let previous_id = if self.active == i {
            // Original TEditorList.GetPreviousEditor: first still-open editor
            // from this tab's PreviousEditors history, else FindNextPage with
            // GoForward=False, which wraps to the last tab for the first tab.
            editor_to_activate_on_close(&self.tabs, i)
        } else {
            active_id
        };
        let unit_index = path.as_deref().and_then(|p| self.project_unit_index(p));
        if let Some(index) = unit_index {
            // Project units keep their layout in the project's .layout file.
            self.save_project_unit_layout(index);
        } else if let Some(path) = path.as_deref() {
            self.add_file_history(path);
        }
        self.tabs.remove(i);
        if self.tabs.is_empty() {
            self.active = 0;
        } else if let Some(id) = previous_id {
            self.active = self
                .tabs
                .iter()
                .position(|t| t.id == id)
                .unwrap_or_else(|| i.min(self.tabs.len() - 1));
        } else {
            self.active = i.min(self.tabs.len() - 1);
        }
        true
    }

    /// Closes all open editor tabs.
    pub(crate) fn close_all(&mut self) -> bool {
        self.with_flow(Resume::CloseAll, Self::close_all_tabs)
    }

    /// Body of `close_all`, run inside its flow.
    fn close_all_tabs(&mut self) -> bool {
        // Original TEditorList.CloseAll closes the first editor repeatedly so a
        // cancelled save prompt leaves the remaining editors untouched.
        while !self.tabs.is_empty() {
            if !self.close(0) {
                return false;
            }
        }
        true
    }

    /// Finds the next occurrence of the search text.
    pub(crate) fn find_next(&mut self) {
        let Some(tab) = self.tabs.get(self.active) else {
            return;
        };
        if self.find.is_empty() {
            return;
        }
        let from = char_index(&tab.text, tab.cursor.0, tab.cursor.1);
        match find_from(&tab.text, &self.find, from) {
            Some(at) => {
                let before: String = tab.text.chars().take(at).collect();
                let line = before.matches('\n').count() + 1;
                let col = before.rsplit('\n').next().unwrap_or("").chars().count() + 1;
                self.goto = Some((line, col, self.find.chars().count()));
            }
            None => self.notice = Some("Text not found".into()),
        }
    }

    /// Finds the previous occurrence of the search text.
    pub(crate) fn find_previous(&mut self) {
        let Some(tab) = self.tabs.get(self.active) else {
            return;
        };
        if self.find.is_empty() {
            return;
        }
        let from = char_index(&tab.text, tab.cursor.0, tab.cursor.1);
        let before: String = tab.text.chars().take(from).collect();
        let at = before
            .rfind(&self.find)
            .map(|byte| before[..byte].chars().count())
            .or_else(|| {
                tab.text
                    .rfind(&self.find)
                    .map(|byte| tab.text[..byte].chars().count())
            });
        match at {
            Some(at) => {
                let (line, col) = line_col(&tab.text, at);
                self.goto = Some((line, col, self.find.chars().count()));
            }
            None => self.notice = Some("Text not found".into()),
        }
    }

    /// Replaces all occurrences in the active tab.
    pub(crate) fn replace_all(&mut self) {
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        let count = tab.text.matches(&self.find).count();
        let before = tab.text.clone();
        tab.text = tab.text.replace(&self.find, &self.replacement);
        crate::ui::editor::fold::remap_after_change(
            &mut tab.collapsed_folds,
            &before,
            &tab.text,
        );
        self.notice = Some(format!("Replaced {count} time(s)"));
    }
}
