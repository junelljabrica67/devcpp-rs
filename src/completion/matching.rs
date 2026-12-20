//! Prefix, fuzzy and custom-item matching.

use super::*;

/// Maps a custom completion kind name to a completion kind.
pub(super) fn parse_kind(name: &str) -> Kind {
    match name.trim().to_ascii_lowercase().as_str() {
        "keyword" => Kind::Keyword,
        "function" | "method" => Kind::Function,
        "type" | "class" | "struct" | "enum" => Kind::Type,
        "directive" | "preprocessor" => Kind::Directive,
        "header" => Kind::Header,
        "macro" | "define" => Kind::Macro,
        _ => Kind::Value,
    }
}

/// Converts a user-defined completion into a completion item. `$0` marks the
/// caret position in `insert`; an empty `insert` falls back to the label.
pub(super) fn custom_completion(c: &CustomCompletion) -> Option<Completion> {
    let label = if c.label.trim().is_empty() {
        let head = c.insert.split("$0").next().unwrap_or("");
        head.trim().to_string()
    } else {
        c.label.clone()
    };
    if label.is_empty() {
        return None;
    }
    let kind = parse_kind(&c.kind);
    let mut insert = if c.insert.is_empty() {
        c.label.clone()
    } else {
        c.insert.clone()
    };
    let mut cursor_back = 0usize;
    if let Some(pos) = insert.find("$0") {
        cursor_back = insert[pos + 2..].chars().count();
        insert.replace_range(pos..pos + 2, "");
    }
    Some(Completion {
        label: label.clone(),
        insert,
        cursor_back,
        kind,
        signature: label.clone(),
        description: c.description.clone(),
        rank: 0,
    })
}

pub(super) fn fuzzy_match(needle_lower: &str, label_lower: &str) -> bool {
    let mut chars = label_lower.chars();
    needle_lower.chars().all(|want| chars.any(|c| c == want))
}

/// Returns how well `label` matches `prefix` (lower is better):
/// 0 exact, 1 case-sensitive prefix, 2 case-insensitive prefix, 3 fuzzy.
pub(super) fn match_score(
    label: &str,
    prefix: &str,
    lower: &str,
    fuzzy: bool,
    show_all: bool,
    case_sensitive: bool,
) -> Option<u8> {
    if show_all || prefix.is_empty() {
        return Some(0);
    }
    if label == prefix {
        return Some(0);
    }
    if label.starts_with(prefix) {
        return Some(1);
    }
    if case_sensitive {
        if fuzzy && fuzzy_match(prefix, label) {
            return Some(3);
        }
        return None;
    }
    let ll = label.to_lowercase();
    if ll == lower {
        return Some(0);
    }
    if ll.starts_with(lower) {
        return Some(2);
    }
    if fuzzy && fuzzy_match(lower, &ll) {
        return Some(3);
    }
    None
}

/// Character indices in `label` matched by `prefix`, for highlighting the
/// typed characters in search results.
pub fn matched_char_indices(label: &str, prefix: &str, case_sensitive: bool) -> Vec<usize> {
    let l: Vec<char> = label.chars().collect();
    let p: Vec<char> = prefix.chars().collect();
    if p.is_empty() || l.is_empty() {
        return Vec::new();
    }
    let eq = |a: char, b: char| {
        if case_sensitive {
            a == b
        } else {
            a.to_lowercase().eq(b.to_lowercase())
        }
    };
    if l.len() >= p.len() && p.iter().zip(&l).all(|(a, b)| eq(*b, *a)) {
        return (0..p.len()).collect();
    }
    let mut out = Vec::new();
    let mut li = 0usize;
    for &pc in &p {
        while li < l.len() {
            if eq(l[li], pc) {
                out.push(li);
                li += 1;
                break;
            }
            li += 1;
        }
    }
    out
}
