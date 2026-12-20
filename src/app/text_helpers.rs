//! Pure helpers for tabs, text positions, brackets and diagnostics colors.

use super::*;

/// Editor tab state and helpers.
impl Tab {
    /// Implements modified.
    pub(crate) fn modified(&self) -> bool {
        self.text != self.saved
    }
}

/// The editor selected after closing an active tab, matching
/// TEditorList.GetPreviousEditor.
pub(crate) fn editor_to_activate_on_close(tabs: &[Tab], closing: usize) -> Option<u64> {
    let tab = tabs.get(closing)?;
    for id in tab.previous_editors.iter().rev() {
        if *id != tab.id
            && tabs
                .iter()
                .enumerate()
                .any(|(i, t)| i != closing && t.id == *id)
        {
            return Some(*id);
        }
    }
    if tabs.len() > 1 {
        let natural = if closing == 0 {
            tabs.len() - 1
        } else {
            closing - 1
        };
        if natural != closing {
            return tabs.get(natural).map(|t| t.id);
        }
    }
    None
}

/// Original dmMain.AddtoHistory ordering: projects are inserted at the top,
/// files are inserted after all project entries. Duplicates are ignored and
/// the history is not truncated (MRUMax only limits the menu entries).
pub(crate) fn insert_history(recent: &mut Vec<String>, path: &str, is_project: bool) {
    if recent.iter().any(|p| p.eq_ignore_ascii_case(path)) {
        return;
    }
    let at = if is_project {
        0
    } else {
        recent
            .iter()
            .position(|p| !App::is_project_path(std::path::Path::new(p)))
            .unwrap_or(recent.len())
    };
    recent.insert(at, path.to_string());
}

/// Returns the matching closing character for an opening bracket.
pub(crate) fn matching_close(open: char) -> Option<char> {
    match open {
        '(' => Some(')'),
        '[' => Some(']'),
        '{' => Some('}'),
        _ => None,
    }
}

/// All bracket pairs in the text as `(open_index, close_index)`, ignoring
/// brackets inside comments, strings and character literals.
pub(crate) fn bracket_pairs(chars: &[char]) -> Vec<(usize, usize)> {
    let mut pairs = Vec::new();
    let mut stack: Vec<(usize, char)> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        if c == '/' && next == Some('/') {
            i += 2;
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '/' && next == Some('*') {
            i += 2;
            while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            i = (i + 2).min(chars.len());
            continue;
        }
        if c == '"' || c == '\'' {
            let quote = c;
            i += 1;
            while i < chars.len() {
                if chars[i] == '\\' {
                    i += 2;
                    continue;
                }
                if chars[i] == quote || chars[i] == '\n' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            continue;
        }
        if let Some(close) = matching_close(c) {
            stack.push((i, close));
        } else if matches!(c, ')' | ']' | '}') {
            if let Some(pos) = stack.iter().rposition(|&(_, close)| close == c) {
                let (open_at, _) = stack[pos];
                stack.truncate(pos);
                pairs.push((open_at, i));
            }
        }
        i += 1;
    }
    pairs.sort_by_key(|&(a, _)| a);
    pairs
}

/// Finds the bracket pair next to the cursor, or the innermost pair enclosing
/// the cursor, as character indices. This keeps the matching closing bracket
/// visibly indicated while editing inside a block.
pub(crate) fn matching_braces(text: &str, cursor: usize) -> Option<(usize, usize)> {
    let chars: Vec<char> = text.chars().collect();
    let cursor = cursor.min(chars.len());
    let pairs = bracket_pairs(&chars);
    let adjacent = pairs
        .iter()
        .copied()
        .filter(|&(a, b)| cursor == a || cursor == a + 1 || cursor == b || cursor == b + 1)
        .min_by_key(|&(a, b)| b - a);
    if adjacent.is_some() {
        return adjacent;
    }
    pairs
        .iter()
        .copied()
        .filter(|&(a, b)| a < cursor && cursor <= b)
        .min_by_key(|&(a, b)| b - a)
}

/// Visual indentation-guide columns for one line. Tabs are rendered as four
/// columns by egui; spaces create guides at each `tab_size` indentation stop.
pub(crate) fn indent_guide_columns(line: &str, tab_size: usize) -> Vec<f32> {
    let unit = tab_size.max(1);
    let mut col = 0usize;
    let mut out = Vec::new();
    for c in line.chars() {
        match c {
            ' ' => {
                col += 1;
                if col.is_multiple_of(unit) {
                    out.push(col as f32);
                }
            }
            '\t' => {
                col += 4;
                out.push(col as f32);
            }
            _ => break,
        }
    }
    out
}

/// Computes indentation guides for every line, carrying them across blank
/// lines when both neighboring lines share the same indentation levels.
pub(crate) fn indent_guides(lines: &[&str], tab_size: usize) -> Vec<Vec<f32>> {
    let mut guides: Vec<Vec<f32>> = lines
        .iter()
        .map(|line| indent_guide_columns(line, tab_size))
        .collect();
    let mut last: Vec<f32> = Vec::new();
    for i in 0..lines.len() {
        if lines[i].trim().is_empty() {
            let next = lines[i + 1..]
                .iter()
                .find(|line| !line.trim().is_empty())
                .map(|line| indent_guide_columns(line, tab_size))
                .unwrap_or_default();
            guides[i] = last.iter().filter(|c| next.contains(c)).copied().collect();
        } else {
            last = guides[i].clone();
        }
    }
    guides
}

/// Character index of a 1-based line and column.
pub(crate) fn char_index(text: &str, line: usize, col: usize) -> usize {
    let mut index = 0;
    for (n, l) in text.split('\n').enumerate() {
        let len = l.chars().count();
        if n + 1 == line {
            return index + col.saturating_sub(1).min(len);
        }
        index += len + 1;
    }
    text.chars().count()
}

/// Next match after `from`, wrapping around. Returns a character index.
pub(crate) fn find_from(text: &str, needle: &str, from: usize) -> Option<usize> {
    let byte = text.char_indices().nth(from).map_or(text.len(), |(b, _)| b);
    let at = text[byte..]
        .find(needle)
        .map(|p| p + byte)
        .or_else(|| text.find(needle))?;
    Some(text[..at].chars().count())
}

/// Converts a character index to a byte offset.
pub(crate) fn byte_index(text: &str, chars: usize) -> usize {
    text.char_indices()
        .nth(chars)
        .map_or(text.len(), |(i, _)| i)
}

/// Converts a byte offset to a zero-based line and column.
pub(crate) fn line_col(text: &str, at: usize) -> (usize, usize) {
    let before: String = text.chars().take(at).collect();
    let line = before.matches('\n').count() + 1;
    let col = before.rsplit('\n').next().unwrap_or("").chars().count() + 1;
    (line, col)
}

/// Returns the foreground color for a compiler message severity.
pub(crate) fn severity_color(severity: Severity) -> Color32 {
    match severity {
        Severity::Error => Color32::from_rgb(0xe0, 0x40, 0x40),
        Severity::Warning => Color32::from_rgb(0xd0, 0x90, 0x20),
        Severity::Note => Color32::from_rgb(0x50, 0x80, 0xd0),
    }
}

/// Returns the background color for a compiler message severity.
pub(crate) fn severity_bg(severity: Severity) -> Color32 {
    match severity {
        Severity::Error => Color32::from_rgba_unmultiplied(0xc0, 0x20, 0x20, 55),
        Severity::Warning => Color32::from_rgba_unmultiplied(0xd0, 0x90, 0x20, 50),
        Severity::Note => Color32::from_rgba_unmultiplied(0x40, 0x70, 0xc0, 40),
    }
}

/// Decodes a bundled PNG icon into an egui texture.
pub(crate) fn load_icon(ctx: &egui::Context, n: u32, data: &[u8]) -> egui::TextureHandle {
    let mut decoder = png::Decoder::new(data);
    decoder.set_transformations(
        png::Transformations::normalize_to_color8() | png::Transformations::ALPHA,
    );
    let mut reader = decoder.read_info().expect("bundled icon");
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).expect("bundled icon");
    let size = [info.width as usize, info.height as usize];
    let image = egui::ColorImage::from_rgba_unmultiplied(size, &buf[..info.buffer_size()]);
    ctx.load_texture(format!("icon{n}"), image, egui::TextureOptions::NEAREST)
}
