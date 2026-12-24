//! Cursor bookkeeping after the text edit has run: cursor restore/state,
//! smart-edit post-processing and breakpoint shifting.

use super::*;

/// What `request_completion` needs after an edit pass.
pub(super) struct AfterEdit {
    pub changed: bool,
    pub focused: bool,
    pub at: usize,
    pub anchor: egui::Pos2,
}

/// Writes a cursor range into the text edit state and remembers it.
pub(super) fn set_cursor(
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
    changed: bool,
    lines_before: usize,
    cursor_line: usize,
) {
    if !changed || tab.breakpoints.is_empty() {
        return;
    }
    let now = tab.text.split('\n').count();
    if now == lines_before {
        return;
    }
    let at = cursor_line.max(1);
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

/// Applies auto-indent / bracket pairing to a fresh source edit and remaps
/// collapsed folds around the inserted text. Returns the new cursor index.
pub(super) fn smart_edit(
    tab: &mut Tab,
    before_source: &str,
    source_at: usize,
    opts: &editops::EditOptions,
) -> Option<usize> {
    let result = editops::process(before_source, &tab.text, source_at, opts);
    if !result.changed {
        return None;
    }
    let previous = tab.text.clone();
    tab.text = result.text;
    fold::remap_after_change(&mut tab.collapsed_folds, &previous, &tab.text);
    Some(result.cursor.unwrap_or(source_at))
}

/// If `source_at` is inside a collapsed block, move it to the end of that
/// block's opening line so the caret stays visible.
pub(super) fn snap_visible(tab: &mut Tab, view: &FoldView, source_at: usize) -> usize {
    if view.display_char(source_at).is_some() {
        return source_at;
    }
    let line = line_col(&tab.text, source_at).0;
    let target = view
        .folds
        .iter()
        .filter(|f| view.collapsed.contains(&f.anchor) && f.hides(line))
        .min_by_key(|f| f.open_line)
        .map(|f| f.anchor + 1);
    if let Some(at) = target {
        let (line, col) = line_col(&tab.text, at);
        tab.cursor = (line, col);
        tab.selected = 0;
        at
    } else {
        view.source_char(0)
    }
}

/// Display range for a source range, expanded to the end of the visible span
/// when part of the source selection is folded away.
pub(super) fn display_range(view: &FoldView, start: usize, end: usize) -> (usize, usize) {
    let d0 = view
        .display_char(start)
        .or_else(|| view.display_char(start.saturating_sub(1)).map(|d| d + 1))
        .unwrap_or_else(|| view.source_char(0));
    let d1 = view
        .display_char(end)
        .or_else(|| {
            (start..=end)
                .rev()
                .find_map(|s| view.display_char(s))
        })
        .unwrap_or(d0);
    (d0, d1.max(d0))
}
