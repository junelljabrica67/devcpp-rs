//! Code folding: fold detection, visible-text mapping and edit translation.
//!
//! `tab.text` always holds the complete source. While folds are collapsed the
//! editor renders [`FoldView::text`] instead and translates cursor positions,
//! decorations and edits through the mappings kept here.

use super::*;
use std::collections::BTreeSet;

/// One collapsible `{ ... }` block, ignoring blocks that have no full line
/// between the opening and closing brace.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Fold {
    /// Source character index of the opening `{`.
    pub(crate) anchor: usize,
    /// Source character index of the matching `}`.
    pub close_anchor: usize,
    /// 1-based source line of the opening `{`.
    pub(crate) open_line: usize,
    /// 1-based source line of the closing `}`.
    pub(crate) close_line: usize,
    /// Hidden source character range when collapsed.
    pub hidden_start: usize,
    pub hidden_end: usize,
}

impl Fold {
    /// Whether `line` (1-based) is hidden while this block is collapsed.
    pub(crate) fn hides(&self, line: usize) -> bool {
        line > self.open_line && line < self.close_line
    }
}

/// Line geometry of a char-indexed string.
#[derive(Clone, Copy)]
struct Line { start: usize, len: usize }

fn lines_of(chars: &[char]) -> Vec<Line> {
    let mut out = Vec::new();
    let mut start = 0usize;
    for (i, &c) in chars.iter().enumerate() {
        if c == '\n' {
            out.push(Line {
                start,
                len: i - start,
            });
            start = i + 1;
        }
    }
    out.push(Line {
        start,
        len: chars.len() - start,
    });
    out
}

/// All foldable blocks in `text`, sorted by opening brace.
pub(crate) fn all_folds(text: &str) -> Vec<Fold> {
    let chars: Vec<char> = text.chars().collect();
    let lines = lines_of(&chars);
    let mut line_of = vec![1usize; chars.len() + 1];
    let mut line = 1usize;
    for (i, &c) in chars.iter().enumerate() {
        line_of[i] = line;
        if c == '\n' {
            line += 1;
        }
    }
    line_of[chars.len()] = line;
    bracket_pairs(&chars)
        .into_iter()
        .filter_map(|(a, b)| {
            if chars.get(a) != Some(&'{') || chars.get(b) != Some(&'}') {
                return None;
            }
            let open_line = line_of[a];
            let close_line = line_of[b];
            if close_line < open_line + 2 {
                return None;
            }
            let hidden_start = lines.get(open_line).map_or(chars.len(), |l| l.start);
            let hidden_end = lines
                .get(close_line - 1)
                .map_or(chars.len(), |l| l.start);
            Some(Fold {
                anchor: a,
                close_anchor: b,
                open_line,
                close_line,
                hidden_start,
                hidden_end,
            })
        })
        .collect()
}

/// Visible text and source/display position maps for a set of collapsed folds.
pub(super) struct FoldView {
    /// Text shown and edited by the editor.
    pub text: String,
    /// Display character boundary -> source character boundary.
    pub char_to_source: Vec<usize>,
    /// Source character boundary -> display character boundary, if visible.
    pub source_to_char: Vec<Option<usize>>,
    /// 0-based display line index -> 1-based source line.
    pub display_source_lines: Vec<usize>,
    /// 0-based source line index -> 1-based display line, if visible.
    pub source_display_lines: Vec<Option<usize>>,
    /// Start character of each display line.
    pub display_line_starts: Vec<usize>,
    /// Width in characters of each display line (excluding its newline).
    pub display_line_lens: Vec<usize>,
    /// All detected fold blocks in the source.
    pub folds: Vec<Fold>,
    /// Hidden source char ranges of the currently collapsed folds.
    pub hidden_ranges: Vec<(usize, usize)>,
    /// Collapsed opening-brace anchors from the last build (after pruning).
    pub collapsed: BTreeSet<usize>,
}

/// Builds the visible view of `text` for the collapsed anchors. Anchors that
/// no longer name a foldable block are pruned from `collapsed`.
pub(super) fn build(text: &str, collapsed: &mut BTreeSet<usize>) -> FoldView {
    let chars: Vec<char> = text.chars().collect();
    let lines = lines_of(&chars);
    let folds = all_folds(text);
    let valid: BTreeSet<usize> = folds.iter().map(|f| f.anchor).collect();
    collapsed.retain(|a| valid.contains(a));

    let mut hidden_line = vec![false; lines.len()];
    let mut hidden_ranges = Vec::new();
    for f in &folds {
        if collapsed.contains(&f.anchor) {
            for line in (f.open_line)..(f.close_line - 1) {
                if let Some(slot) = hidden_line.get_mut(line) {
                    *slot = true;
                }
            }
            hidden_ranges.push((f.hidden_start, f.hidden_end));
        }
    }

    let mut display = String::with_capacity(text.len());
    let mut char_to_source = Vec::with_capacity(chars.len() + 1);
    let mut source_to_char = vec![None; chars.len() + 1];
    let mut display_source_lines = Vec::new();
    let mut source_display_lines = vec![None; lines.len()];
    let mut display_line_starts = Vec::new();
    let mut display_line_lens = Vec::new();
    let mut dlen = 0usize;

    for (l, info) in lines.iter().enumerate() {
        if hidden_line[l] {
            continue;
        }
        let display_line = display_source_lines.len() + 1;
        display_source_lines.push(l + 1);
        source_display_lines[l] = Some(display_line);
        display_line_starts.push(dlen);
        display_line_lens.push(info.len);

        for k in 0..info.len {
            let s = info.start + k;
            char_to_source.push(s);
            source_to_char[s] = Some(dlen);
            display.push(chars[s]);
            dlen += 1;
        }
        if l + 1 < lines.len() {
            let nl = info.start + info.len;
            if nl < chars.len() && chars[nl] == '\n' {
                char_to_source.push(nl);
                source_to_char[nl] = Some(dlen);
                display.push('\n');
                dlen += 1;
            }
        }
    }
    char_to_source.push(chars.len());
    source_to_char[chars.len()] = Some(dlen);

    FoldView {
        text: display,
        char_to_source,
        source_to_char,
        display_source_lines,
        source_display_lines,
        display_line_starts,
        display_line_lens,
        folds,
        hidden_ranges,
        collapsed: collapsed.clone(),
    }
}

impl FoldView {
    /// 1-based source line shown on 1-based display line `display_line`.
    pub(super) fn source_line(&self, display_line: usize) -> Option<usize> {
        self.display_source_lines
            .get(display_line.saturating_sub(1))
            .copied()
    }

    /// 1-based display line showing 1-based source line `source_line`.
    pub(super) fn display_line(&self, source_line: usize) -> Option<usize> {
        self.source_display_lines
            .get(source_line.saturating_sub(1))
            .copied()
            .flatten()
    }

    /// Display character boundary for a source character boundary.
    pub(super) fn display_char(&self, source_char: usize) -> Option<usize> {
        self.source_to_char
            .get(source_char)
            .copied()
            .flatten()
    }

    /// Source character boundary for a display character boundary.
    pub(super) fn source_char(&self, display_char: usize) -> usize {
        self.char_to_source
            .get(display_char)
            .copied()
            .or_else(|| self.char_to_source.last().copied())
            .unwrap_or(0)
    }

    /// Start character and character width of a 1-based display line.
    pub(super) fn display_line_span(&self, display_line: usize) -> (usize, usize) {
        let i = display_line.saturating_sub(1);
        (
            self.display_line_starts.get(i).copied().unwrap_or(0),
            self.display_line_lens.get(i).copied().unwrap_or(0),
        )
    }

    /// The outermost fold whose opening brace is on `source_line`.
    pub(super) fn fold_at_line(&self, source_line: usize) -> Option<Fold> {
        self.display_line(source_line)?;
        self.folds
            .iter()
            .filter(|f| f.open_line == source_line)
            .max_by_key(|f| f.close_line)
            .copied()
    }
}

/// How a display-text edit was translated into the source.
#[derive(Clone, Copy, Debug)]
pub(super) struct DiffMap {
    /// Length of the common display prefix (same in old and new display).
    pub prefix: usize,
    /// End of the replaced range in the old display.
    pub old_end: usize,
    /// End of the replacement in the new display.
    pub new_end: usize,
    /// First replaced source character.
    pub source_start: usize,
    pub removed: usize,
    pub inserted: usize,
}

impl DiffMap {
    /// Maps a cursor in the edited display back to a source character index.
    pub(super) fn source_cursor(&self, view: &FoldView, display_cursor: usize) -> usize {
        if display_cursor <= self.prefix {
            view.source_char(display_cursor)
        } else if display_cursor < self.new_end {
            self.source_start + (display_cursor - self.prefix).min(self.inserted)
        } else {
            let old_display = display_cursor + self.old_end - self.new_end;
            let old_source = view.source_char(old_display);
            (old_source + self.inserted).saturating_sub(self.removed)
        }
    }
}

/// Result of applying a display-text edit to the source.
pub(super) enum DisplayEdit {
    /// The display text did not change.
    None,
    /// The edit was applied to the source.
    Applied(DiffMap),
    /// The edit crossed a folded block; folds were expanded and the edit was
    /// discarded so hidden code is never accidentally modified.
    Expanded,
}

/// Applies the difference between `old_display` and `new_display` to `text`
/// through the mappings in `view`.
pub(super) fn apply_display_edit(
    text: &mut String,
    collapsed: &mut BTreeSet<usize>,
    view: &FoldView,
    old_display: &str,
    new_display: &str,
) -> DisplayEdit {
    let old_chars: Vec<char> = old_display.chars().collect();
    let new_chars: Vec<char> = new_display.chars().collect();
    if old_chars == new_chars {
        return DisplayEdit::None;
    }
    let min_len = old_chars.len().min(new_chars.len());
    let mut prefix = 0usize;
    while prefix < min_len && old_chars[prefix] == new_chars[prefix] {
        prefix += 1;
    }
    let mut suffix = 0usize;
    while suffix < min_len - prefix
        && old_chars[old_chars.len() - 1 - suffix] == new_chars[new_chars.len() - 1 - suffix]
    {
        suffix += 1;
    }
    let old_end = old_chars.len() - suffix;
    let new_end = new_chars.len() - suffix;

    let s0 = view.source_char(prefix);
    let s1 = view.source_char(old_end);
    if s1 < s0 {
        return DisplayEdit::Expanded;
    }
    let removed = s1 - s0;
    if removed > 0
        && view
            .hidden_ranges
            .iter()
            .any(|&(h0, h1)| s0 < h1 && h0 < s1)
    {
        // Expand every collapsed fold whose hidden body overlaps the edit.
        let touched: Vec<usize> = view
            .folds
            .iter()
            .filter(|f| {
                collapsed.contains(&f.anchor)
                    && s0 < f.hidden_end
                    && f.hidden_start < s1
            })
            .map(|f| f.anchor)
            .collect();
        if touched.is_empty() {
            collapsed.clear();
        } else {
            for anchor in touched {
                collapsed.remove(&anchor);
            }
        }
        return DisplayEdit::Expanded;
    }

    let inserted_text: String = new_chars[prefix..new_end].iter().collect();
    let inserted = new_end - prefix;
    let byte_start = byte_index(text, s0);
    let byte_end = byte_index(text, s1);
    text.replace_range(byte_start..byte_end, &inserted_text);
    adjust_anchors(collapsed, s0, removed, inserted);
    DisplayEdit::Applied(DiffMap {
        prefix,
        old_end,
        new_end,
        source_start: s0,
        removed,
        inserted,
    })
}

/// Shifts collapsed anchors after replacing `removed` source characters at
/// `at` with `inserted` characters.
pub(crate) fn adjust_anchors(
    collapsed: &mut BTreeSet<usize>,
    at: usize,
    removed: usize,
    inserted: usize,
) {
    if removed == 0 && inserted == 0 {
        return;
    }
    let old = std::mem::take(collapsed);
    for anchor in old {
        if anchor < at {
            collapsed.insert(anchor);
        } else if anchor < at + removed {
            // The opening brace itself was edited away.
        } else {
            collapsed.insert(anchor - removed + inserted);
        }
    }
}

/// Remaps collapsed anchors after an arbitrary source-text replacement (for
/// edits made outside the text editor, such as completion or replace-all).
pub(crate) fn remap_after_change(
    collapsed: &mut BTreeSet<usize>,
    old: &str,
    new: &str,
) {
    if old == new || collapsed.is_empty() {
        return;
    }
    let old_chars: Vec<char> = old.chars().collect();
    let new_chars: Vec<char> = new.chars().collect();
    let min_len = old_chars.len().min(new_chars.len());
    let mut prefix = 0usize;
    while prefix < min_len && old_chars[prefix] == new_chars[prefix] {
        prefix += 1;
    }
    let mut suffix = 0usize;
    while suffix < min_len - prefix
        && old_chars[old_chars.len() - 1 - suffix] == new_chars[new_chars.len() - 1 - suffix]
    {
        suffix += 1;
    }
    let removed = old_chars.len() - prefix - suffix;
    let inserted = new_chars.len() - prefix - suffix;
    adjust_anchors(collapsed, prefix, removed, inserted);
}

/// Toggles one folded block.
pub(crate) fn toggle(collapsed: &mut BTreeSet<usize>, anchor: usize) {
    if !collapsed.remove(&anchor) {
        collapsed.insert(anchor);
    }
}

/// Expands every fold that hides `source_line` (1-based).
pub(super) fn expand_to_line(
    collapsed: &mut BTreeSet<usize>,
    text: &str,
    source_line: usize,
) {
    if collapsed.is_empty() {
        return;
    }
    let remove: Vec<usize> = all_folds(text)
        .into_iter()
        .filter(|f| collapsed.contains(&f.anchor) && f.hides(source_line))
        .map(|f| f.anchor)
        .collect();
    for anchor in remove {
        collapsed.remove(&anchor);
    }
}

/// Collapses every foldable block in `text`.
pub(crate) fn collapse_all(collapsed: &mut BTreeSet<usize>, text: &str) {
    collapsed.clear();
    collapsed.extend(all_folds(text).into_iter().map(|f| f.anchor));
}

/// Expands every folded block.
pub(crate) fn expand_all(collapsed: &mut BTreeSet<usize>) {
    collapsed.clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn anchors(text: &str) -> Vec<usize> {
        all_folds(text).into_iter().map(|f| f.anchor).collect()
    }

    #[test]
    fn detects_multiline_brace_blocks_only() {
        let text = "int main() {\n    if (x) {\n        y();\n    }\n    return 0;\n}\n";
        let folds = all_folds(text);
        assert_eq!(folds.len(), 2);
        assert_eq!(
            (folds[0].open_line, folds[0].close_line),
            (1, 6)
        );
        assert_eq!(
            (folds[1].open_line, folds[1].close_line),
            (2, 4)
        );
        assert!(folds[0].hides(2));
        assert!(!folds[0].hides(6));
        assert!(all_folds("int main() {\n}\n").is_empty());
        assert!(all_folds("int main() { return 0; }\n").is_empty());
        // Braces in strings and comments do not create folds.
        assert!(all_folds("{\n    \"}\" // }\n").is_empty());
    }

    #[test]
    fn builds_visible_text_and_mappings() {
        let text = "int main() {\n    return 0;\n}\n";
        let mut collapsed = BTreeSet::new();
        let anchor = anchors(text)[0];
        collapsed.insert(anchor);
        let view = build(text, &mut collapsed);
        assert_eq!(view.text, "int main() {\n}\n");
        assert_eq!(view.display_source_lines, vec![1, 3, 4]);
        assert_eq!(view.display_line(2), None);
        assert_eq!(view.display_line(3), Some(2));
        let close = text.chars().position(|c| c == '}').unwrap();
        assert_eq!(view.display_char(close), Some(13));
        assert_eq!(view.source_char(13), close);
        assert_eq!(view.display_line_span(1), (0, 12));
        assert_eq!(view.display_line_span(2), (13, 1));
    }

    #[test]
    fn prunes_stale_anchors() {
        let text = "int main() {\n    return 0;\n}\n";
        let mut collapsed = BTreeSet::from([999usize]);
        let view = build(text, &mut collapsed);
        assert!(collapsed.is_empty());
        assert_eq!(view.text, text);
    }

    #[test]
    fn applies_edits_through_visible_mapping() {
        let text = "int main() {\n    return 0;\n}\n";
        let mut collapsed = BTreeSet::from([anchors(text)[0]]);
        let view = build(text, &mut collapsed);
        let mut source = text.to_string();
        // Type `x` just before the visible closing brace.
        let new_display = view.text.replacen("}", "x}", 1);
        match apply_display_edit(&mut source, &mut collapsed, &view, &view.text, &new_display) {
            DisplayEdit::Applied(map) => {
                assert_eq!(map.source_cursor(&view, 14), 28);
            }
            _ => panic!("edit should apply"),
        }
        assert!(source.contains("\nx}\n"));
        assert!(!collapsed.is_empty());
    }

    #[test]
    fn edits_across_a_fold_expand_it_instead() {
        let text = "int main() {\n    return 0;\n}\n";
        let mut collapsed = BTreeSet::from([anchors(text)[0]]);
        let view = build(text, &mut collapsed);
        let mut source = text.to_string();
        // Remove the newline between the header and the closing brace.
        let old = view.text.clone();
        let new = old.replacen('\n', "", 1);
        let result = apply_display_edit(&mut source, &mut collapsed, &view, &old, &new);
        assert!(matches!(result, DisplayEdit::Expanded));
        assert_eq!(source, text);
        assert!(collapsed.is_empty());
    }

    #[test]
    fn remaps_anchors_after_external_change() {
        let mut collapsed = BTreeSet::from([20usize]);
        remap_after_change(&mut collapsed, "0123456789", "aa0123456789");
        assert_eq!(collapsed, BTreeSet::from([22usize]));
        let mut collapsed = BTreeSet::from([5usize]);
        remap_after_change(&mut collapsed, "0123456789", "0123456789!!");
        assert_eq!(collapsed, BTreeSet::from([5usize]));
        let mut collapsed = BTreeSet::from([2usize]);
        remap_after_change(&mut collapsed, "0123456789", "3456789");
        assert!(collapsed.is_empty());
    }

    #[test]
    fn expands_and_collapses_all() {
        let text = "int main() {\n    if (x) {\n        y();\n    }\n}\n";
        let mut collapsed = BTreeSet::new();
        collapse_all(&mut collapsed, text);
        assert_eq!(collapsed.len(), 2);
        expand_to_line(&mut collapsed, text, 3);
        assert!(collapsed.is_empty());
        collapse_all(&mut collapsed, text);
        expand_all(&mut collapsed);
        assert!(collapsed.is_empty());
    }
}
