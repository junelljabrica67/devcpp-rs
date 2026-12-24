//! Code-completion popup state, matching and keyboard handling.

use super::*;
use crate::completion;

impl App {
    /// Collects open and project source files for code completion.
    pub(crate) fn completion_files(&self) -> Vec<(String, String)> {
        let Some(tab) = self.tabs.get(self.active) else {
            return Vec::new();
        };
        let mut files = vec![(tab.name.clone(), tab.text.clone())];
        let mut seen: Vec<PathBuf> = tab.path.iter().cloned().collect();
        for t in &self.tabs {
            if t.id == tab.id {
                continue;
            }
            files.push((t.name.clone(), t.text.clone()));
            if let Some(p) = &t.path {
                seen.push(p.clone());
            }
        }
        if let Some(p) = &self.project {
            for f in p.files() {
                if seen.contains(&f) {
                    continue;
                }
                if let Ok(text) = std::fs::read_to_string(&f) {
                    let name = f
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned();
                    files.push((name, text));
                    seen.push(f);
                }
            }
        }
        files
    }

    /// Handles keyboard navigation and acceptance for the completion popup.
    pub(crate) fn handle_completion_keys(&mut self, ctx: &egui::Context, modal: bool) {
        if modal || self.completion.is_none() {
            return;
        }
        let Some(tab) = self.tabs.get(self.active) else {
            return;
        };
        let id = egui::Id::new(("editor", tab.id));
        if ctx.memory(|m| m.focused()) != Some(id) {
            return;
        }
        let (mut down, mut up, mut accept, mut dismiss) = (false, false, false, false);
        let accept_choice = self.settings.theme_config.ac_accept.clone();
        let accept_tab = matches!(accept_choice.as_str(), "Tab" | "Tab or Enter");
        let accept_enter = matches!(accept_choice.as_str(), "Enter" | "Tab or Enter");
        ctx.input_mut(|i| {
            if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
                down = true;
            } else if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                up = true;
            }
            if (accept_enter && i.consume_key(Modifiers::NONE, Key::Enter))
                || (accept_tab && i.consume_key(Modifiers::NONE, Key::Tab))
            {
                accept = true;
            }
            if i.consume_key(Modifiers::NONE, Key::Escape) {
                dismiss = true;
            }
        });
        if accept {
            self.accept_completion();
            return;
        }
        if dismiss {
            self.completion_due = None;
            if let Some(popup) = self.completion.take() {
                self.completion_suppress = Some((popup.start, popup.prefix));
            }
            return;
        }
        if let Some(popup) = self.completion.as_mut() {
            let count = popup.candidates.len();
            if count > 0 {
                if down {
                    popup.selected = (popup.selected + 1) % count;
                }
                if up {
                    popup.selected = (popup.selected + count - 1) % count;
                }
            }
        }
    }

    /// Inserts the selected completion candidate into the active tab.
    pub(crate) fn accept_completion(&mut self) {
        self.completion_due = None;
        let Some(popup) = self.completion.take() else {
            return;
        };
        let Some(completion) = popup.candidates.get(popup.selected).cloned() else {
            return;
        };
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        let len = tab.text.chars().count();
        let start = popup.start.min(len);
        let end = popup.end.min(len).max(start);
        let current_prefix: String = tab.text.chars().skip(start).take(end - start).collect();
        if !popup.prefix.is_empty() && current_prefix != popup.prefix {
            return;
        }
        let mut insert = completion.insert.clone();
        let mut cursor_back = completion.cursor_back;
        let mut advance = 0usize;
        if completion.kind == CompletionKind::Function && tab.text.chars().nth(end) == Some('(') {
            insert = completion.label.clone();
            cursor_back = 0;
        }
        if completion.kind == CompletionKind::Header {
            if let ContextKind::Header { delim, open } = popup.context {
                if open {
                    let closer = match delim {
                        IncludeDelim::Angle => '>',
                        IncludeDelim::Quote => '"',
                    };
                    if tab.text.chars().nth(end) == Some(closer) {
                        advance = 1;
                    } else {
                        insert.push(closer);
                    }
                }
            }
        }
        let byte_start = byte_index(&tab.text, start);
        let byte_end = byte_index(&tab.text, end);
        let before = tab.text.clone();
        tab.text.replace_range(byte_start..byte_end, &insert);
        crate::ui::editor::fold::remap_after_change(
            &mut tab.collapsed_folds,
            &before,
            &tab.text,
        );
        let new_at = start + insert.chars().count() - cursor_back + advance;
        let (line, col) = line_col(&tab.text, new_at);
        tab.cursor = (line, col);
        let path = tab.path.clone();
        self.goto = Some((line, col, 0));
        self.completion_suppress = None;
        if let Some(path) = path {
            self.messages.retain(|m| m.file != path);
        }
    }

    /// Refreshes completion candidates for the current cursor context.
    pub(crate) fn update_completion(
        &mut self,
        cursor_at: usize,
        changed: bool,
        focused: bool,
        force: bool,
        anchor: egui::Pos2,
    ) {
        let Some(tab) = self.tabs.get(self.active) else {
            self.completion = None;
            return;
        };
        let theme = &self.settings.theme_config;
        if !theme.ac_enabled {
            self.completion = None;
            return;
        }
        let context = completion::context_at(&tab.text, cursor_at);
        let start = context.start;
        let prefix = context.prefix.clone();
        let in_code = !completion::in_comment_or_string(&tab.text, cursor_at);
        let quote_header = matches!(
            context.kind,
            ContextKind::Header {
                delim: IncludeDelim::Quote,
                ..
            }
        );
        let min_prefix = theme.ac_min_prefix.clamp(1, 5) as usize;
        let auto = focused
            && match context.kind {
                ContextKind::Directive => in_code,
                ContextKind::Header { .. } => in_code || quote_header,
                ContextKind::Normal => in_code && prefix.chars().count() >= min_prefix,
            };
        let suppressed = self.completion_suppress.as_ref() == Some(&(start, prefix.clone()));
        if !force && (!focused || !auto || suppressed) {
            self.completion = None;
            return;
        }
        if !changed && !force {
            if let Some(popup) = self.completion.as_mut() {
                if popup.start == start && popup.prefix == prefix && popup.context == context.kind {
                    popup.end = cursor_at;
                    popup.anchor = anchor;
                    return;
                }
            }
        }
        let files = self.completion_files();
        let mut candidates = completion::suggest_in_context_with_settings(
            &files,
            &context,
            force && prefix.is_empty(),
            &self.settings,
        );
        candidates.truncate(self.settings.theme_config.ac_max_visible.clamp(1, 15) as usize);
        if candidates.is_empty() {
            self.completion = None;
            return;
        }
        let selected = self
            .completion
            .as_ref()
            .filter(|p| p.start == start && p.prefix == prefix && p.context == context.kind)
            .map_or(0, |p| p.selected.min(candidates.len() - 1));
        self.completion = Some(CompletionPopup {
            start,
            end: cursor_at,
            prefix,
            context: context.kind,
            candidates,
            selected,
            anchor,
        });
        self.completion_suppress = None;
    }

    /// Schedules or displays a code-completion popup at the anchor position.
    pub(crate) fn request_completion(
        &mut self,
        ctx: &egui::Context,
        tab_id: u64,
        req: CompletionRequest,
    ) {
        if !self.settings.theme_config.ac_enabled {
            self.completion = None;
            self.completion_due = None;
            return;
        }
        if !req.focused {
            self.completion = None;
            self.completion_due = None;
            return;
        }
        let delay = self.settings.theme_config.ac_delay_ms.min(2000) as u64;
        if req.force || delay == 0 {
            self.completion_due = None;
            self.update_completion(
                req.cursor_at,
                req.changed,
                req.focused,
                req.force,
                req.anchor,
            );
            return;
        }
        if req.changed {
            // Delay before opening/refreshing the popup; typing resets the timer.
            self.completion = None;
            let due = std::time::Instant::now() + std::time::Duration::from_millis(delay);
            self.completion_due = Some(PendingCompletion {
                due,
                tab_id,
                at: req.cursor_at,
                anchor: req.anchor,
            });
            ctx.request_repaint_after(std::time::Duration::from_millis(delay));
        } else if self.completion.is_some() {
            self.update_completion(req.cursor_at, false, req.focused, false, req.anchor);
        }
    }

    /// Shows a delayed completion popup once its due time has elapsed.
    pub(crate) fn tick_completion(&mut self, ctx: &egui::Context, tab_id: u64) {
        let Some(pending) = self.completion_due.take() else {
            return;
        };
        if pending.tab_id != tab_id {
            return;
        }
        let now = std::time::Instant::now();
        if now < pending.due {
            ctx.request_repaint_after(pending.due - now);
            self.completion_due = Some(pending);
            return;
        }
        if !self.settings.theme_config.ac_enabled {
            self.completion = None;
            return;
        }
        let focused = ctx.memory(|m| m.focused()) == Some(egui::Id::new(("editor", tab_id)));
        if !focused {
            self.completion = None;
            return;
        }
        self.update_completion(pending.at, true, true, false, pending.anchor);
    }
}
