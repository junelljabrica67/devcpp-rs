//! Central source editor, split view and completion popup.
//!
//! `editor()` is the orchestrator; the heavy lifting lives in the child
//! modules: [`style`] (resolved settings), [`fold`] (code folding and
//! source/display mapping), [`marks`] and [`brackets`] (decorations),
//! [`caret`] (cursor bookkeeping), [`popup`] and [`other_view`].

mod brackets;
mod caret;
pub(crate) mod fold;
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

use caret::{
    display_range, set_cursor, shift_breakpoints, smart_edit, snap_visible, AfterEdit,
};
use fold::{DisplayEdit, FoldView};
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
    view: &FoldView,
) -> (AfterEdit, Option<usize>) {
    let st = inp.st;
    let lines_before = tab.text.split('\n').count();
    let before_source = tab.text.clone();
    let before_display = view.text.clone();
    let (gutter, _) = ui.allocate_exact_size(egui::vec2(gutter_px, 0.0), egui::Sense::hover());
    let back_slot = ui.painter().add(egui::Shape::Noop);
    let mut layouter = st.layouter(egui::Id::new(style::EDITOR_PANE));
    let mut display = before_display.clone();
    let mut output = egui::TextEdit::multiline(&mut display)
        .id(inp.id)
        .code_editor()
        .frame(false)
        .desired_width(f32::INFINITY)
        .desired_rows(40)
        .layouter(&mut layouter)
        .show(ui);

    let cursor_before_source = char_index(&before_source, tab.cursor.0, tab.cursor.1);
    let selected_before = tab.selected;
    let focused = output.response.has_focus();

    // Translate any change TextEdit made to the visible text back to source.
    let edit = fold::apply_display_edit(
        &mut tab.text,
        &mut tab.collapsed_folds,
        view,
        &before_display,
        &display,
    );
    let mut restore_now = false;
    let mut source_at = cursor_before_source;
    let mut source_anchor = cursor_before_source;
    let mut source_selected = selected_before;
    match &edit {
        DisplayEdit::Applied(map) => {
            if let Some(c) = output.cursor_range {
                source_at = map.source_cursor(view, c.primary.ccursor.index);
                source_anchor = map.source_cursor(view, c.secondary.ccursor.index);
                source_selected = source_at.abs_diff(source_anchor);
            }
            if let Some(new_at) = smart_edit(tab, &before_source, source_at, inp.edit_opts) {
                source_at = new_at;
                source_anchor = source_at;
                source_selected = 0;
                restore_now = true;
            }
            let (line, col) = line_col(&tab.text, source_at);
            tab.cursor = (line, col);
            tab.selected = source_selected;
        }
        DisplayEdit::Expanded => {
            // The edit crossed a folded region: keep the source intact and
            // restore the pre-edit caret while the fold expands.
            source_at = cursor_before_source;
            source_anchor = source_at;
            source_selected = selected_before;
            let (line, col) = line_col(&tab.text, source_at);
            tab.cursor = (line, col);
            tab.selected = source_selected;
            restore_now = true;
            ui.ctx().request_repaint();
        }
        DisplayEdit::None => {
            if let Some((line, col, len)) = inp.goto {
                source_at = char_index(&tab.text, line, col);
                source_anchor = (source_at + len).min(tab.text.chars().count());
                tab.cursor = (line, col);
                tab.selected = len;
                restore_now = true;
            } else if tab.restore_cursor {
                source_at = char_index(&tab.text, tab.cursor.0, tab.cursor.1);
                source_anchor = source_at;
                restore_now = true;
            } else if let Some(c) = output.cursor_range {
                source_at = view.source_char(c.primary.ccursor.index);
                source_anchor = view.source_char(c.secondary.ccursor.index);
                source_selected = source_at.abs_diff(source_anchor);
                let (line, col) = line_col(&tab.text, source_at);
                tab.cursor = (line, col);
                tab.selected = source_selected;
            }
        }
    }

    let mut post_view = fold::build(&tab.text, &mut tab.collapsed_folds);
    source_at = snap_visible(tab, &post_view, source_at);
    if post_view.display_char(source_anchor).is_none() {
        source_anchor = source_at;
    }

    let changed = tab.text != before_source;
    let cursor_line_for_bp = tab.cursor.0;
    shift_breakpoints(tab, changed, lines_before, cursor_line_for_bp);

    let char_w = ui
        .fonts(|f| f.glyph_width(&highlight::editor_font(st.size), ' '))
        .max(1.0);
    let guide_cols = if st.show_indent_guides {
        let text_lines: Vec<&str> = tab.text.split('\n').collect();
        indent_guides(&text_lines, st.tab_size)
    } else {
        Vec::new()
    };
    let current_line = tab.cursor.0;
    let total_lines = tab.text.split('\n').count();
    let matching_brace = matching_braces(&tab.text, source_at);
    let mut marks = Marks::default();
    {
        let ctx = PaintCtx {
            st,
            output: &output,
            tab,
            view: &post_view,
            diagnostics: inp.diagnostics,
            stopped_line: inp
                .stopped
                .as_ref()
                .filter(|s| tab.path.as_ref() == Some(&s.0))
                .map(|s| s.1),
            current_line,
            matching_brace,
            gutter,
            char_w,
            digit_count,
            id: inp.id,
            total_lines,
            guide_cols,
        };
        marks::paint_rows(ui, &ctx, &mut marks);
        marks::paint_right_margin(ui, &ctx, &mut marks);
        brackets::paint_matching(&ctx, &mut marks);
        marks::paint_diagnostics(&ctx, &mut marks);
    }
    let toggled = marks.toggled;
    let toggled_fold = marks.toggled_fold;
    marks::flush(ui, st, back_slot, marks);

    // Clicking a gutter fold box collapses or expands that block.
    if let Some(anchor) = toggled_fold {
        fold::toggle(&mut tab.collapsed_folds, anchor);
        post_view = fold::build(&tab.text, &mut tab.collapsed_folds);
        if tab.collapsed_folds.contains(&anchor) {
            let cursor_line = tab.cursor.0;
            if let Some(f) = post_view.folds.iter().find(|f| f.anchor == anchor) {
                if f.hides(cursor_line) {
                    let (line, col) = line_col(&tab.text, f.anchor + 1);
                    tab.cursor = (line, col);
                }
            }
        }
        tab.selected = 0;
        source_at = char_index(&tab.text, tab.cursor.0, tab.cursor.1);
        source_at = snap_visible(tab, &post_view, source_at);
        source_anchor = source_at;
        tab.restore_cursor = true;
        restore_now = true;
        ui.ctx().request_repaint();
    }

    // Store the cursor into the TextEdit state whenever the display text
    // changed underneath it (goto, restore, fold toggle, smart edit or a
    // fold-invalidating edit). Otherwise egui's own state is already right.
    if inp.goto.is_some()
        || restore_now
        || tab.restore_cursor
        || (changed && post_view.text != display)
    {
        let (primary_display, anchor_display) = if let Some((line, col, len)) = inp.goto {
            let start = char_index(&tab.text, line, col);
            let end = (start + len).min(tab.text.chars().count());
            display_range(&post_view, start, end)
        } else {
            let primary = post_view
                .display_char(source_at)
                .unwrap_or_else(|| post_view.source_char(0));
            let anchor = post_view.display_char(source_anchor).unwrap_or(primary);
            (primary, anchor)
        };
        set_cursor(
            ui,
            &mut output,
            inp.id,
            CCursorRange::two(
                CCursor::new(primary_display),
                CCursor::new(anchor_display),
            ),
        );
        if inp.goto.is_some() {
            let display_chars = display.chars().count();
            let rect = output
                .galley
                .pos_from_ccursor(CCursor::new(primary_display.min(display_chars)));
            ui.scroll_to_rect(
                rect.translate(output.galley_pos.to_vec2()),
                Some(egui::Align::Center),
            );
            ui.ctx().request_repaint();
        }
        tab.restore_cursor = false;
    }

    let display_chars = display.chars().count();
    let display_at = if post_view.text == display {
        post_view
            .display_char(source_at)
            .unwrap_or(display_chars)
            .min(display_chars)
    } else {
        output
            .cursor_range
            .map(|c| c.primary.ccursor.index)
            .unwrap_or(0)
            .min(display_chars)
    };
    let caret = output.galley.pos_from_ccursor(CCursor::new(display_at));
    let anchor = output.galley_pos + egui::vec2(caret.left(), caret.bottom() + 2.0);
    (
        AfterEdit {
            changed,
            focused,
            at: source_at,
            anchor,
        },
        toggled,
    )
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
            if let Some((line, _, _)) = inp.goto {
                fold::expand_to_line(&mut tab.collapsed_folds, &tab.text, line);
            }
            let source_lines = tab.text.split('\n').count();
            let digit_count = st.digit_count(source_lines);
            let gutter_px = st.gutter_px(digit_count);
            let row_h = ui
                .fonts(|f| f.row_height(&highlight::editor_font(st.size)))
                .max(1.0);
            let char_w = ui
                .fonts(|f| f.glyph_width(&highlight::editor_font(st.size), ' '))
                .max(1.0);
            let view = fold::build(&tab.text, &mut tab.collapsed_folds);
            let top_display = (tab.top_line.max(1)..=source_lines)
                .find_map(|line| view.display_line(line))
                .unwrap_or(1);
            let restore = tab.restore_scroll.then(|| {
                egui::vec2(
                    tab.left_char.saturating_sub(1) as f32 * char_w + gutter_px,
                    top_display.saturating_sub(1) as f32 * row_h,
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
                    let (after, toggled) =
                        edit_row(ui, tab, inp, gutter_px, digit_count, &view);
                    result = (Some(after), toggled);
                });
            });
            let offset = scroll.state.offset;
            let display_line = ((offset.y.max(0.0) / row_h).round() as usize + 1).max(1);
            tab.top_line = view
                .source_line(display_line)
                .or_else(|| view.source_line(display_line.saturating_sub(1)))
                .unwrap_or(1);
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn run_frame(
        ctx: &egui::Context,
        tab: &mut Tab,
        st: &EditorStyle,
        opts: &editops::EditOptions,
        goto: Option<(usize, usize, usize)>,
        events: Vec<egui::Event>,
    ) -> egui::FullOutput {
        let id = egui::Id::new(("editor", tab.id));
        let inp = FrameInput {
            st,
            diagnostics: &[],
            stopped: &None,
            goto,
            edit_opts: opts,
            id,
        };
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 600.0),
            )),
            events,
            ..Default::default()
        };
        ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let _ = editor_pane(ui, tab, &inp);
            });
        })
    }

    fn frame(
        ctx: &egui::Context,
        tab: &mut Tab,
        st: &EditorStyle,
        opts: &editops::EditOptions,
        events: Vec<egui::Event>,
    ) -> egui::FullOutput {
        run_frame(ctx, tab, st, opts, None, events)
    }

    fn make_tab(id: u64, text: &str) -> Tab {
        Tab {
            id,
            path: None,
            name: "demo.c".into(),
            text: text.into(),
            saved: text.into(),
            cursor: (1, 1),
            selected: 0,
            top_line: 1,
            left_char: 1,
            restore_cursor: false,
            restore_scroll: false,
            breakpoints: BTreeSet::new(),
            collapsed_folds: BTreeSet::new(),
            previous_editors: Vec::new(),
        }
    }

    fn render(tab: &mut Tab) {
        let ctx = egui::Context::default();
        let settings = Settings::defaults();
        highlight::install_fonts(&ctx, &settings.editor_font, &settings.gutter_font);
        let st = EditorStyle::from_settings(&settings, &tab.name);
        let opts = editops::EditOptions::from_settings(&settings);
        frame(&ctx, tab, &st, &opts, Vec::new());
        frame(&ctx, tab, &st, &opts, Vec::new());
    }

    fn click_pos(
        ctx: &egui::Context,
        tab: &mut Tab,
        st: &EditorStyle,
        opts: &editops::EditOptions,
        pos: egui::Pos2,
    ) {
        let press = egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        };
        let release = egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        };
        frame(
            ctx,
            tab,
            st,
            opts,
            vec![egui::Event::PointerMoved(pos), press],
        );
        frame(ctx, tab, st, opts, vec![release]);
        frame(ctx, tab, st, opts, Vec::new());
    }

    fn count_line_shapes(shapes: &[egui::epaint::ClippedShape], color: Color32) -> usize {
        fn stroke_matches(stroke: &egui::epaint::PathStroke, color: Color32) -> bool {
            matches!(
                stroke.color,
                egui::epaint::ColorMode::Solid(c) if c == color
            )
        }
        fn walk(shape: &egui::Shape, color: Color32) -> usize {
            match shape {
                egui::Shape::LineSegment { stroke, .. } => {
                    usize::from(stroke_matches(stroke, color))
                }
                egui::Shape::Path(path) => usize::from(stroke_matches(&path.stroke, color)),
                egui::Shape::Vec(items) => items.iter().map(|s| walk(s, color)).sum(),
                _ => 0,
            }
        }
        shapes.iter().map(|s| walk(&s.shape, color)).sum()
    }

    #[test]
    fn paints_collapsed_and_expanded_folds() {
        let text = "int main() {\n    int x = 0;\n    return x;\n}\n";
        let mut tab = make_tab(1, text);
        tab.collapsed_folds = BTreeSet::from([fold::all_folds(text)[0].anchor]);
        render(&mut tab);
        assert_eq!(tab.text, text);
        fold::expand_all(&mut tab.collapsed_folds);
        tab.restore_cursor = true;
        render(&mut tab);
        assert_eq!(tab.text, text);
    }

    #[test]
    fn clicking_fold_box_toggles_the_block() {
        let text = "int main() {\n    int x = 0;\n    return x;\n}\n";
        let mut tab = make_tab(2, text);
        let ctx = egui::Context::default();
        let settings = Settings::defaults();
        highlight::install_fonts(&ctx, &settings.editor_font, &settings.gutter_font);
        let st = EditorStyle::from_settings(&settings, &tab.name);
        let opts = editops::EditOptions::from_settings(&settings);
        frame(&ctx, &mut tab, &st, &opts, Vec::new());
        let anchor = fold::all_folds(text)[0].anchor;
        let fold_id = egui::Id::new(("editor", tab.id)).with(("fold", anchor));
        let pos = ctx
            .read_response(fold_id)
            .expect("fold box response")
            .rect
            .center();
        click_pos(&ctx, &mut tab, &st, &opts, pos);
        assert_eq!(tab.collapsed_folds, BTreeSet::from([anchor]));
        assert!(tab.breakpoints.is_empty());
        // The header line and its fold box stay in place, so click again.
        let pos = ctx
            .read_response(fold_id)
            .expect("fold box response")
            .rect
            .center();
        click_pos(&ctx, &mut tab, &st, &opts, pos);
        assert!(tab.collapsed_folds.is_empty());
    }

    #[test]
    fn clicking_fold_guide_toggles_block_without_toggling_breakpoint() {
        let text = "int main() {\n    int x = 0;\n    return x;\n}\n";
        let mut tab = make_tab(3, text);
        let ctx = egui::Context::default();
        let settings = Settings::defaults();
        highlight::install_fonts(&ctx, &settings.editor_font, &settings.gutter_font);
        let st = EditorStyle::from_settings(&settings, &tab.name);
        let opts = editops::EditOptions::from_settings(&settings);
        frame(&ctx, &mut tab, &st, &opts, Vec::new());
        let anchor = fold::all_folds(text)[0].anchor;
        let guide_id = egui::Id::new(("editor", tab.id)).with(("fold-guide", anchor));
        let latest = |ctx: &egui::Context, id: egui::Id| {
            ctx.viewport(|vp| vp.prev_pass.widgets.get(id).map(|w| w.interact_rect))
                .expect("fold guide response")
        };
        let pos = latest(&ctx, guide_id).center();
        click_pos(&ctx, &mut tab, &st, &opts, pos);
        assert_eq!(tab.collapsed_folds, BTreeSet::from([anchor]));
        assert!(tab.breakpoints.is_empty());

        let pos = latest(&ctx, guide_id).center();
        click_pos(&ctx, &mut tab, &st, &opts, pos);
        assert!(tab.collapsed_folds.is_empty());
        assert!(tab.breakpoints.is_empty());
    }

    #[test]
    fn collapsing_moves_hidden_caret_and_clears_selection() {
        let text = "int main() {\n    int x = 0;\n    return x;\n}\n";
        let mut tab = make_tab(4, text);
        tab.cursor = (3, 5);
        tab.selected = 4;
        tab.restore_cursor = true;
        let ctx = egui::Context::default();
        let settings = Settings::defaults();
        highlight::install_fonts(&ctx, &settings.editor_font, &settings.gutter_font);
        let st = EditorStyle::from_settings(&settings, &tab.name);
        let opts = editops::EditOptions::from_settings(&settings);
        frame(&ctx, &mut tab, &st, &opts, Vec::new());
        frame(&ctx, &mut tab, &st, &opts, Vec::new());
        let anchor = fold::all_folds(text)[0].anchor;
        let fold_id = egui::Id::new(("editor", tab.id)).with(("fold", anchor));
        let pos = ctx
            .read_response(fold_id)
            .expect("fold box response")
            .rect
            .center();
        click_pos(&ctx, &mut tab, &st, &opts, pos);
        assert_eq!(tab.collapsed_folds, BTreeSet::from([anchor]));
        assert_eq!(tab.cursor, (1, text.lines().next().unwrap().chars().count() + 1));
        assert_eq!(tab.selected, 0);
    }

    #[test]
    fn goto_to_hidden_line_expands_the_fold() {
        let text = "int main() {\n    int x = 0;\n    return x;\n}\n";
        let mut tab = make_tab(5, text);
        tab.collapsed_folds = BTreeSet::from([fold::all_folds(text)[0].anchor]);
        let ctx = egui::Context::default();
        let settings = Settings::defaults();
        highlight::install_fonts(&ctx, &settings.editor_font, &settings.gutter_font);
        let st = EditorStyle::from_settings(&settings, &tab.name);
        let opts = editops::EditOptions::from_settings(&settings);
        run_frame(&ctx, &mut tab, &st, &opts, Some((2, 5, 0)), Vec::new());
        assert!(tab.collapsed_folds.is_empty());
        assert_eq!(tab.cursor, (2, 5));
    }

    #[test]
    fn edit_crossing_a_fold_expands_it_and_keeps_the_source() {
        let text = "int main() {\n    int x = 0;\n    return x;\n}\n";
        let mut tab = make_tab(6, text);
        let anchor = fold::all_folds(text)[0].anchor;
        tab.collapsed_folds = BTreeSet::from([anchor]);
        tab.cursor = (4, 1);
        tab.restore_cursor = true;
        let ctx = egui::Context::default();
        let settings = Settings::defaults();
        highlight::install_fonts(&ctx, &settings.editor_font, &settings.gutter_font);
        let st = EditorStyle::from_settings(&settings, &tab.name);
        let opts = editops::EditOptions::from_settings(&settings);
        ctx.memory_mut(|m| m.request_focus(egui::Id::new(("editor", tab.id))));
        frame(&ctx, &mut tab, &st, &opts, Vec::new());
        frame(&ctx, &mut tab, &st, &opts, Vec::new());
        // Backspace at the start of the closing brace would delete the line
        // break that stands in for the hidden body.
        frame(
            &ctx,
            &mut tab,
            &st,
            &opts,
            vec![egui::Event::Key {
                key: Key::Backspace,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
        frame(&ctx, &mut tab, &st, &opts, Vec::new());
        assert_eq!(tab.text, text);
        assert!(tab.collapsed_folds.is_empty());
        assert_eq!(tab.cursor, (4, 1));
    }

    #[test]
    fn fold_guide_visibility_follows_collapse_and_matching_brace() {
        let text = "int main() {\n    if (x) {\n        y();\n    }\n    return 0;\n}\n";
        let mut settings = Settings::defaults();
        if let Some(c) = settings.colors.iter_mut().find(|c| c.name == "Fold Guide") {
            c.fg = [10, 20, 30, 255];
        }
        let guide_color = Color32::from_rgb(10, 20, 30);
        let st = EditorStyle::from_settings(&settings, "demo.c");
        let opts = editops::EditOptions::from_settings(&settings);
        let ctx = egui::Context::default();
        highlight::install_fonts(&ctx, &settings.editor_font, &settings.gutter_font);
        let mut tab = make_tab(7, text);
        let folds = fold::all_folds(text);
        let outer = folds.iter().find(|f| f.open_line == 1).unwrap().anchor;
        let inner = folds.iter().find(|f| f.open_line == 2).unwrap().anchor;

        // Caret before the opening brace: no matching pair and no hover -> no guide.
        tab.cursor = (1, 1);
        tab.restore_cursor = true;
        frame(&ctx, &mut tab, &st, &opts, Vec::new());
        let out = frame(&ctx, &mut tab, &st, &opts, Vec::new());
        assert_eq!(count_line_shapes(&out.shapes, guide_color), 0);

        // Caret inside the outer block but before the inner brace: outer guide only.
        tab.cursor = (2, 5);
        tab.restore_cursor = true;
        let out = frame(&ctx, &mut tab, &st, &opts, Vec::new());
        assert_eq!(count_line_shapes(&out.shapes, guide_color), 1);

        // Caret inside the inner block: the inner guide is highlighted.
        tab.cursor = (3, 9);
        tab.restore_cursor = true;
        let out = frame(&ctx, &mut tab, &st, &opts, Vec::new());
        assert_eq!(count_line_shapes(&out.shapes, guide_color), 1);

        // A collapsed fold always shows its guide, even with the caret outside.
        tab.cursor = (1, 1);
        tab.collapsed_folds = BTreeSet::from([outer]);
        tab.restore_cursor = true;
        let out = frame(&ctx, &mut tab, &st, &opts, Vec::new());
        assert_eq!(count_line_shapes(&out.shapes, guide_color), 1);
        let _ = inner;
    }
}
