//! Cursor bookkeeping after the text edit has run: jump-to-line, cursor
//! restore, smart-edit post-processing and breakpoint shifting.

use super::*;

/// What `request_completion` needs after an edit pass.
pub(super) struct AfterEdit {
    pub changed: bool,
    pub focused: bool,
    pub at: usize,
    pub anchor: egui::Pos2,
}

fn set_cursor(
    ui: &egui::Ui,
    output: &mut egui::text_edit::TextEditOutput,
    id: egui::Id,
    range: CCursorRange,
) {
    output.state.cursor.set_char_range(Some(range));
    output.state.clone().store(ui.ctx(), id);
}

/// Keeps breakpoints beside their code when lines are added or removed.
pub(super) fn shift_breakpoints(
    tab: &mut Tab,
    output: &egui::text_edit::TextEditOutput,
    lines_before: usize,
) {
    let now = tab.text.split('\n').count();
    if !output.response.changed() || now == lines_before || tab.breakpoints.is_empty() {
        return;
    }
    let at = output
        .cursor_range
        .map_or(1, |c| c.primary.pcursor.paragraph + 1);
    let moved = now as isize - lines_before as isize;
    tab.breakpoints = tab
        .breakpoints
        .iter()
        .map(|&b| {
            if b as isize > at as isize - moved.max(0) {
                (b as isize + moved).max(1) as usize
            } else {
                b
            }
        })
        .collect();
}

/// Applies a pending goto / cursor restore, or records the live cursor, and
/// returns the cursor position as a char index.
fn sync_cursor(
    ui: &egui::Ui,
    tab: &mut Tab,
    output: &mut egui::text_edit::TextEditOutput,
    id: egui::Id,
    goto: Option<(usize, usize, usize)>,
) -> usize {
    let mut restored = None;
    if let Some((line, col, len)) = goto {
        let at = char_index(&tab.text, line, col);
        set_cursor(
            ui,
            output,
            id,
            CCursorRange::two(CCursor::new(at), CCursor::new(at + len)),
        );
        tab.cursor = (line, col);
        let rect = output.galley.pos_from_ccursor(CCursor::new(at));
        ui.scroll_to_rect(
            rect.translate(output.galley_pos.to_vec2()),
            Some(egui::Align::Center),
        );
        ui.ctx().request_repaint();
    } else if tab.restore_cursor {
        let at = char_index(&tab.text, tab.cursor.0, tab.cursor.1);
        set_cursor(
            ui,
            output,
            id,
            CCursorRange::two(CCursor::new(at), CCursor::new(at)),
        );
        tab.restore_cursor = false;
        restored = Some(at);
    } else if let Some(c) = output.cursor_range {
        tab.cursor = (
            c.primary.pcursor.paragraph + 1,
            c.primary.pcursor.offset + 1,
        );
        tab.selected = c.primary.ccursor.index.abs_diff(c.secondary.ccursor.index);
    }
    if let Some((line, col, _)) = goto {
        char_index(&tab.text, line, col)
    } else if let Some(at) = restored {
        at
    } else {
        output
            .cursor_range
            .map(|c| c.primary.ccursor.index)
            .unwrap_or_else(|| char_index(&tab.text, tab.cursor.0, tab.cursor.1))
    }
}

/// Runs auto-indent / bracket pairing on a fresh edit; returns the possibly
/// moved cursor.
fn smart_edit(
    ui: &egui::Ui,
    tab: &mut Tab,
    output: &mut egui::text_edit::TextEditOutput,
    id: egui::Id,
    before: &str,
    at: usize,
    opts: &editops::EditOptions,
) -> usize {
    let result = editops::process(before, &tab.text, at, opts);
    if !result.changed {
        return at;
    }
    tab.text = result.text;
    let new_at = result.cursor.unwrap_or(at);
    set_cursor(
        ui,
        output,
        id,
        CCursorRange::two(CCursor::new(new_at), CCursor::new(new_at)),
    );
    let (l, c) = line_col(&tab.text, new_at);
    tab.cursor = (l, c);
    tab.selected = 0;
    ui.ctx().request_repaint();
    new_at
}

/// Finishes an edit pass: cursor sync, smart edit and completion anchor.
pub(super) fn finish_edit(
    ui: &egui::Ui,
    tab: &mut Tab,
    mut output: egui::text_edit::TextEditOutput,
    id: egui::Id,
    goto: Option<(usize, usize, usize)>,
    before: &str,
    opts: &editops::EditOptions,
) -> AfterEdit {
    let mut at = sync_cursor(ui, tab, &mut output, id, goto);
    let changed = output.response.changed();
    if changed {
        at = smart_edit(ui, tab, &mut output, id, before, at, opts);
    }
    let caret = output.galley.pos_from_ccursor(CCursor::new(at));
    let anchor = output.galley_pos + egui::vec2(caret.left(), caret.bottom() + 2.0);
    AfterEdit {
        changed,
        focused: output.response.has_focus(),
        at,
        anchor,
    }
}
