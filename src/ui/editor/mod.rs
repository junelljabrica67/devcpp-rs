//! Central source editor, split view and completion popup.
//!
//! `editor()` is the orchestrator; the heavy lifting lives in the child
//! modules: [`style`] (resolved settings), [`marks`] and [`brackets`]
//! (decorations), [`caret`] (cursor bookkeeping), [`popup`] and
//! [`other_view`].

mod brackets;
mod caret;
mod marks;
mod other_view;
mod popup;
mod style;

use crate::app::*;
use crate::compiler::{Message, Severity};
use crate::completion::{self, Completion};
use crate::editops;
use crate::highlight;
use crate::model::*;
use eframe::egui::{self, text::CCursor, text::CCursorRange, Color32, Key, Modifiers};

use caret::{finish_edit, shift_breakpoints, AfterEdit};
use marks::{Marks, PaintCtx};
use style::{rgb, rgba, EditorStyle};

/// Per-frame inputs of the editor pane that do not change while drawing.
struct FrameInput<'a> {
    st: &'a EditorStyle,
    diagnostics: &'a [Message],
    stopped: &'a Option<(std::path::PathBuf, usize)>,
    goto: Option<(usize, usize, usize)>,
    edit_opts: &'a editops::EditOptions,
    id: egui::Id,
}

/// Draws the text edit with gutter and decorations and returns what the
/// completion machinery needs.
fn edit_row(
    ui: &mut egui::Ui,
    tab: &mut Tab,
    inp: &FrameInput,
    gutter_px: f32,
    digit_count: usize,
) -> (AfterEdit, Option<usize>) {
    let st = inp.st;
    let lines = tab.text.split('\n').count();
    let (gutter, _) = ui.allocate_exact_size(egui::vec2(gutter_px, 0.0), egui::Sense::hover());
    let back_slot = ui.painter().add(egui::Shape::Noop);
    let mut layouter = st.layouter(egui::Id::new(style::EDITOR_PANE));
    let before_text = tab.text.clone();
    let output = egui::TextEdit::multiline(&mut tab.text)
        .id(inp.id)
        .code_editor()
        .frame(false)
        .desired_width(f32::INFINITY)
        .desired_rows(40)
        .layouter(&mut layouter)
        .show(ui);

    let cursor_at = inp
        .goto
        .map(|(line, col, _)| char_index(&tab.text, line, col))
        .or_else(|| output.cursor_range.map(|c| c.primary.ccursor.index))
        .unwrap_or_else(|| char_index(&tab.text, tab.cursor.0, tab.cursor.1));
    let current_line = inp.goto.map(|(line, _, _)| line).unwrap_or(tab.cursor.0);
    let char_w = ui
        .fonts(|f| f.glyph_width(&highlight::editor_font(st.size), ' '))
        .max(1.0);
    let guide_cols = if st.show_indent_guides {
        let text_lines: Vec<&str> = tab.text.split('\n').collect();
        indent_guides(&text_lines, st.tab_size)
    } else {
        Vec::new()
    };
    let mut marks = Marks::default();
    {
        let ctx = PaintCtx {
            st,
            output: &output,
            tab,
            diagnostics: inp.diagnostics,
            stopped_line: inp
                .stopped
                .as_ref()
                .filter(|s| tab.path.as_ref() == Some(&s.0))
                .map(|s| s.1),
            current_line,
            gutter,
            char_w,
            digit_count,
            id: inp.id,
            total_lines: lines,
            guide_cols,
        };
        marks::paint_rows(ui, &ctx, &mut marks);
        marks::paint_right_margin(ui, &ctx, &mut marks);
        brackets::paint_matching(&ctx, cursor_at, &mut marks);
        marks::paint_diagnostics(&ctx, &mut marks);
    }
    let toggled = marks.toggled;
    marks::flush(ui, st, back_slot, marks);
    shift_breakpoints(tab, &output, lines);
    let after = finish_edit(
        ui,
        tab,
        output,
        inp.id,
        inp.goto,
        &before_text,
        inp.edit_opts,
    );
    (after, toggled)
}

/// Draws the scrolling editor area for `tab`.
fn editor_pane(
    ui: &mut egui::Ui,
    tab: &mut Tab,
    inp: &FrameInput,
) -> (Option<AfterEdit>, Option<usize>) {
    let st = inp.st;
    let mut result = (None, None);
    egui::Frame::none()
        .fill(st.bg)
        .inner_margin(4.0)
        .show(ui, |ui| {
            ui.visuals_mut().override_text_color = None;
            ui.visuals_mut().text_cursor.stroke.color = rgb(st.selection_fg);
            ui.visuals_mut().selection.bg_fill = rgb(st.selection_bg);
            let digit_count = st.digit_count(tab.text.split('\n').count());
            let gutter_px = st.gutter_px(digit_count);
            let row_h = ui
                .fonts(|f| f.row_height(&highlight::editor_font(st.size)))
                .max(1.0);
            let char_w = ui
                .fonts(|f| f.glyph_width(&highlight::editor_font(st.size), ' '))
                .max(1.0);
            let restore = tab.restore_scroll.then(|| {
                egui::vec2(
                    tab.left_char.saturating_sub(1) as f32 * char_w + gutter_px,
                    tab.top_line.saturating_sub(1) as f32 * row_h,
                )
            });
            let mut area = egui::ScrollArea::both()
                .id_salt(tab.id)
                .auto_shrink(false)
                .scroll_bar_visibility(st.scroll_visibility());
            if let Some(offset) = restore {
                area = area.scroll_offset(offset);
            }
            let scroll = area.show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    let (after, toggled) = edit_row(ui, tab, inp, gutter_px, digit_count);
                    result = (Some(after), toggled);
                });
            });
            let offset = scroll.state.offset;
            tab.top_line = ((offset.y.max(0.0) / row_h).round() as usize + 1).max(1);
            tab.left_char =
                (((offset.x.max(0.0) - gutter_px).max(0.0) / char_w).round() as usize + 1).max(1);
            if restore.is_some() {
                tab.restore_scroll = false;
            }
        });
    result
}

impl App {
    /// Draws the active editor pane.
    pub(crate) fn editor(&mut self, ui: &mut egui::Ui) {
        if self.tabs.is_empty() {
            self.empty_editor(ui);
            return;
        }
        if self.incremental {
            self.incremental_search_bar(ui);
        }
        if self.settings.tab_location != "Bottom" {
            self.tab_bar(ui);
        }
        let modal = self.prompt.is_some()
            || self.notice.is_some()
            || self.confirm.is_some()
            || self.options.is_some();
        let force = self.completion_shortcut(ui, modal);
        self.handle_completion_keys(ui.ctx(), modal);
        let goto = self.goto.take();
        let active_name = self
            .tabs
            .get(self.active)
            .map(|t| t.name.clone())
            .unwrap_or_default();
        let st = EditorStyle::from_settings(&self.settings, &active_name);
        let edit_opts = editops::EditOptions::from_settings(&self.settings);
        let stopped = self.debug_line.clone();
        let diagnostics = self.active_diagnostics();
        let focus = !self.events.is_empty() || goto.is_some();
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        let id = egui::Id::new(("editor", tab.id));
        if !modal && (focus || ui.memory(|m| m.focused().is_none())) {
            ui.memory_mut(|m| m.request_focus(id));
        }
        let inp = FrameInput {
            st: &st,
            diagnostics: &diagnostics,
            stopped: &stopped,
            goto,
            edit_opts: &edit_opts,
            id,
        };
        let (after_edit, toggled) = editor_pane(ui, tab, &inp);
        if let Some(line) = toggled {
            self.toggle_breakpoint(line);
        }
        self.after_editor_frame(ui, after_edit, force);
    }

    /// Placeholder shown when no file is open.
    fn empty_editor(&mut self, ui: &mut egui::Ui) {
        EditorStyle::clear_layout_cache(ui.ctx(), &[style::EDITOR_PANE, style::OTHER_PANE]);
        let mut create = false;
        let mut open = false;
        ui.vertical_centered(|ui| {
            ui.add_space(80.0);
            ui.heading("No files open");
            ui.label("Create a new source file or open an existing file.");
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                create = ui.button("New File").clicked();
                open = ui.button("Open File...").clicked();
            });
        });
        if create {
            self.new_tab();
        }
        if open {
            let ctx = ui.ctx().clone();
            self.act(&ctx, Action::Open);
        }
    }

    /// The Ctrl+Space "force completion" shortcut; true when it fired.
    fn completion_shortcut(&mut self, ui: &egui::Ui, modal: bool) -> bool {
        let editor_id = self
            .tabs
            .get(self.active)
            .map(|t| egui::Id::new(("editor", t.id)));
        let focused = editor_id.is_some_and(|id| ui.memory(|m| m.focused() == Some(id)));
        if !modal
            && focused
            && self.settings.theme_config.ac_enabled
            && ui
                .ctx()
                .input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Space))
        {
            self.completion_suppress = None;
            return true;
        }
        false
    }

    /// The incremental search bar above the editor.
    fn incremental_search_bar(&mut self, ui: &mut egui::Ui) {
        let mut close = false;
        ui.horizontal(|ui| {
            ui.label("Incremental Search:");
            let r = ui.text_edit_singleline(&mut self.incremental_text);
            if self.incremental_focus {
                r.request_focus();
                self.incremental_focus = false;
            }
            if r.changed() {
                self.find = self.incremental_text.clone();
                if !self.find.is_empty() {
                    self.find_next();
                }
            }
            if ui.button("Close").clicked() {
                close = true;
            }
        });
        if ui.input(|i| i.key_pressed(Key::Escape)) {
            close = true;
        }
        if close {
            self.incremental = false;
        }
        ui.separator();
    }

    /// Compiler messages that belong to the active file.
    fn active_diagnostics(&self) -> Vec<Message> {
        let Some(tab) = self.tabs.get(self.active) else {
            return Vec::new();
        };
        match &tab.path {
            Some(path) => self
                .messages
                .iter()
                .filter(|m| &m.file == path)
                .cloned()
                .collect(),
            None => Vec::new(),
        }
    }

    /// Clears stale diagnostics after an edit and drives completion.
    fn after_editor_frame(&mut self, ui: &egui::Ui, after_edit: Option<AfterEdit>, force: bool) {
        let active_id = self.tabs.get(self.active).map(|t| t.id).unwrap_or(0);
        if let Some(AfterEdit {
            changed,
            focused,
            at,
            anchor,
        }) = after_edit
        {
            if changed {
                let path = self.tabs.get(self.active).and_then(|t| t.path.clone());
                if let Some(path) = path {
                    self.messages.retain(|m| m.file != path);
                }
            }
            self.request_completion(
                ui.ctx(),
                active_id,
                CompletionRequest {
                    cursor_at: at,
                    changed,
                    focused,
                    force,
                    anchor,
                },
            );
        }
        self.tick_completion(ui.ctx(), active_id);
        self.completion_popup(ui.ctx());
    }
}
