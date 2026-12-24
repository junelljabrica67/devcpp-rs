//! Maps a click in the Colors preview to the color element it hit.

use super::*;

/// Maps a click position inside the live preview to a color element name.
pub(super) fn clicked_element_name(metrics: &PreviewMetrics, pos: egui::Pos2) -> &'static str {
    let row = ((pos.y - metrics.content_top) / metrics.row_h.max(1.0))
        .floor()
        .max(0.0) as usize;
    let row = row.min(LIVE_SAMPLE.len().saturating_sub(1));
    let line = LIVE_SAMPLE[row];
    if pos.x < metrics.text_x - 2.0 {
        let fold_x = preview_fold_x(metrics.text_x);
        let dx = (pos.x - fold_x).abs();
        if dx <= 6.5 && PREVIEW_FOLDS.iter().any(|(open, _)| *open == row) {
            return "Fold Marker";
        }
        if dx <= 3.0
            && PREVIEW_FOLDS
                .iter()
                .any(|(open, close)| row > *open && row <= *close)
        {
            return "Fold Guide";
        }
        return match row {
            7 => "Active Breakpoint",
            8 => "Breakpoint",
            12 => "Error Line",
            _ => "Line Numbers",
        };
    }
    let col = ((pos.x - metrics.text_x) / metrics.char_w.max(1.0))
        .floor()
        .max(0.0) as usize;
    if let Some(name) = classify_clicked_token(line, col) {
        return name;
    }
    let chars: Vec<char> = line.chars().collect();
    if matches!(row, 2 | 9) && matches!(chars.get(col), Some('{') | Some('}')) {
        return "Matching Bracket";
    }
    match row {
        7 => "Active Breakpoint",
        8 => "Selection",
        12 => "Error Line",
        _ => "Identifier",
    }
}

/// Classifies the token under a character column of a preview line.
pub(super) fn classify_clicked_token(line: &str, col: usize) -> Option<&'static str> {
    let chars: Vec<char> = line.chars().collect();
    if col >= chars.len() {
        return None;
    }
    let mut classes: Vec<Option<&'static str>> = vec![None; chars.len()];
    if line.trim_start().starts_with('#') {
        classes.fill(Some("Preprocessor"));
        return classes[col];
    }
    mark_comment_and_quotes(&chars, &mut classes);
    mark_words_and_numbers(&chars, &mut classes);
    classes[col]
}

/// Marks comment, string and character literal spans in a line.
pub(super) fn mark_comment_and_quotes(chars: &[char], classes: &mut [Option<&'static str>]) {
    let n = chars.len();
    let mut i = 0;
    while i < n {
        if classes[i].is_some() {
            i += 1;
            continue;
        }
        if chars[i] == '/' && i + 1 < n && chars[i + 1] == '/' {
            for c in &mut classes[i..] {
                *c = Some("Comment");
            }
            return;
        }
        if chars[i] == '"' || chars[i] == '\'' {
            let quote = chars[i];
            let name = if quote == '"' { "String" } else { "Character" };
            let start = i;
            i += 1;
            while i < n {
                if chars[i] == '\\' && i + 1 < n {
                    i += 2;
                    continue;
                }
                if chars[i] == quote {
                    i += 1;
                    break;
                }
                i += 1;
            }
            for c in &mut classes[start..i.min(n)] {
                *c = Some(name);
            }
            continue;
        }
        i += 1;
    }
}

/// Marks identifiers, keywords, assembler words and numbers in a line.
pub(super) fn mark_words_and_numbers(chars: &[char], classes: &mut [Option<&'static str>]) {
    let n = chars.len();
    let mut i = 0;
    while i < n {
        if classes[i].is_some() {
            i += 1;
            continue;
        }
        let c = chars[i];
        if c.is_ascii_digit() {
            let start = i;
            while i < n && (chars[i].is_ascii_alphanumeric() || chars[i] == '.' || chars[i] == '_')
            {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let name = number_element(&word);
            for slot in &mut classes[start..i] {
                *slot = Some(name);
            }
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < n && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let name = highlight::keyword_style_name(&word);
            for slot in &mut classes[start..i] {
                *slot = Some(name);
            }
            continue;
        }
        i += 1;
    }
}

/// Returns the color element name for a numeric literal token.
pub(super) fn number_element(word: &str) -> &'static str {
    let lower = word.to_ascii_lowercase();
    if lower.starts_with("0x") {
        "Hexadecimal"
    } else if lower.contains('.') || lower.contains('e') || lower.ends_with('f') {
        "Float"
    } else if lower.starts_with('0')
        && lower.len() > 1
        && lower.chars().all(|c| ('0'..='7').contains(&c))
    {
        "Octal"
    } else {
        "Number"
    }
}
