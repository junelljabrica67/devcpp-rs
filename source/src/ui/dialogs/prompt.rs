//! Prompt dialog for Find, Goto, Replace and related inputs.

use crate::app::*;
use crate::symbols;
use crate::ui::dialogs::{dialog_window, Dialog, DialogSpec};
use eframe::egui::{self, Key};

impl App {
    /// Draws the active prompt dialog.
    pub(crate) fn prompt_window(&mut self, ctx: &egui::Context) {
        let Some(kind) = self.prompt else { return };
        let title = match kind {
            Prompt::Find => "Find",
            Prompt::Goto => "Goto Line",
            Prompt::Replace => "Replace All",
            Prompt::FindFiles => "Find in Files",
            Prompt::ReplaceFiles => "Replace in Files",
            Prompt::Watch => "Add Watch",
            Prompt::Parameters => "Program Parameters",
            Prompt::GotoFunction => "Goto Function",
            Prompt::ClassName => "New Class",
        };
        let (mut ok, mut cancel) = (false, false);
        let spec = DialogSpec::fixed("prompt", title, [380.0, 160.0]);
        let (_, open) = dialog_window(ctx, self, &spec, |ui, app| {
            let r = ui.text_edit_singleline(&mut app.input);
            ok = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            cancel = ui.input(|i| i.key_pressed(Key::Escape));
            if matches!(kind, Prompt::Replace | Prompt::ReplaceFiles) {
                ui.label("Replace with:");
                ui.text_edit_singleline(&mut app.replacement);
            } else if !ok && !cancel {
                r.request_focus();
            }
            ui.horizontal(|ui| {
                ok |= ui.button("OK").clicked();
                cancel |= ui.button("Cancel").clicked();
            });
        });
        if !open {
            cancel = true;
        }
        self.handle_prompt_result(ctx, kind, ok, cancel);
    }

    /// Applies or dismisses the prompt result after its window closes.
    fn handle_prompt_result(&mut self, _ctx: &egui::Context, kind: Prompt, ok: bool, cancel: bool) {
        if ok || cancel {
            self.prompt = None;
            let _ = self.settings.save();
        }
        if !ok || (self.input.is_empty() && kind != Prompt::Parameters) {
            return;
        }
        self.apply_prompt_input(kind);
    }

    /// Applies the entered prompt text for the requested prompt kind.
    fn apply_prompt_input(&mut self, kind: Prompt) {
        match kind {
            Prompt::Find => {
                self.find = self.input.clone();
                self.find_next();
            }
            Prompt::Replace => {
                self.find = self.input.clone();
                self.replace_all();
            }
            Prompt::FindFiles => {
                self.find = self.input.clone();
                self.find_in_files();
            }
            Prompt::ReplaceFiles => {
                self.find = self.input.clone();
                self.replace_in_files();
            }
            Prompt::Watch => {
                self.watches.push((self.input.clone(), "?".into()));
                if self.debugger.as_ref().is_some_and(|d| !d.running) {
                    self.ask_watches();
                }
            }
            Prompt::Goto => {
                if let Ok(line) = self.input.trim().parse::<usize>() {
                    self.goto = Some((line.max(1), 1, 0));
                }
            }
            Prompt::Parameters => {
                self.settings.parameters = self.input.clone();
                if let Err(e) = self.settings.save() {
                    self.notice = Some(format!("Cannot save the parameters: {e}"));
                }
            }
            Prompt::GotoFunction => self.goto_named_function(),
            Prompt::ClassName => self.create_class(&self.input.clone()),
        }
    }

    /// Moves the editor to the function matching the prompt query.
    fn goto_named_function(&mut self) {
        let query = self.input.trim().to_lowercase();
        let found = self.tabs.get(self.active).and_then(|tab| {
            let symbols = symbols::scan(&tab.text);
            symbols
                .iter()
                .find(|s| !s.is_type && s.name.to_lowercase() == query)
                .or_else(|| {
                    symbols
                        .iter()
                        .find(|s| !s.is_type && s.name.to_lowercase().contains(&query))
                })
                .map(|s| s.line)
        });
        match found {
            Some(line) => self.goto = Some((line, 1, 0)),
            None => self.notice = Some(format!("Function '{}' not found.", self.input.trim())),
        }
    }
}

/// Prompt dialog wrapper implementing the shared dialog lifecycle.
pub struct PromptDialog;

impl Dialog for PromptDialog {
    /// Draws the active prompt window.
    fn show(&mut self, ctx: &egui::Context, app: &mut App) {
        app.prompt_window(ctx);
    }
    /// Applies the current prompt input.
    fn apply(&mut self, app: &mut App) {
        app.prompt = None;
        app.incremental = false;
    }
    /// Cancels the active prompt.
    fn cancel(&mut self, app: &mut App) {
        app.prompt = None;
        app.incremental = false;
    }
}
