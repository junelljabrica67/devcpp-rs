//! Text scanning: identifiers, comments and strings, declarations in files.

use super::*;

pub(super) fn is_keyword(word: &str) -> bool {
    KEYWORDS.iter().any(|(k, _)| *k == word)
}

pub(super) fn char_before(text: &str, at: usize) -> (usize, String) {
    let chars: Vec<char> = text.chars().collect();
    let mut start = at.min(chars.len());
    while start > 0 && (chars[start - 1].is_alphanumeric() || chars[start - 1] == '_') {
        start -= 1;
    }
    (start, chars[start..at.min(chars.len())].iter().collect())
}

/// Returns the identifier prefix ending at the cursor and where it starts.
pub fn identifier_before(text: &str, at: usize) -> (usize, String) {
    char_before(text, at)
}

/// True when the character at `at` is inside a comment or string literal.
pub fn in_comment_or_string(text: &str, at: usize) -> bool {
    #[derive(Clone, Copy, PartialEq)]
    enum State {
        Normal,
        Line,
        Block,
        String,
        Char,
    }
    let chars: Vec<char> = text.chars().collect();
    let at = at.min(chars.len());
    let mut state = State::Normal;
    let mut i = 0;
    while i < at {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        match state {
            State::Normal => {
                if c == '/' && next == Some('/') {
                    state = State::Line;
                    i += 2;
                    continue;
                }
                if c == '/' && next == Some('*') {
                    state = State::Block;
                    i += 2;
                    continue;
                }
                if c == '"' {
                    state = State::String;
                } else if c == '\'' {
                    state = State::Char;
                }
            }
            State::Line => {
                if c == '\n' {
                    state = State::Normal;
                }
            }
            State::Block => {
                if c == '*' && next == Some('/') {
                    state = State::Normal;
                    i += 2;
                    continue;
                }
            }
            State::String | State::Char => {
                let quote = if state == State::String { '"' } else { '\'' };
                if c == '\\' {
                    i += 2;
                    continue;
                }
                if c == quote || c == '\n' {
                    state = State::Normal;
                }
            }
        }
        i += 1;
    }
    state != State::Normal
}

pub(super) fn doc_comment(lines: &[&str], decl: usize) -> String {
    let Some(_) = lines.get(decl) else {
        return String::new();
    };
    let mut start = decl;
    while start > 0 {
        let line = lines[start - 1].trim();
        if line.is_empty() {
            break;
        }
        if line.starts_with("//") {
            start -= 1;
        } else if line.ends_with("*/") {
            let mut k = start - 1;
            loop {
                if lines[k].contains("/*") || k == 0 {
                    break;
                }
                k -= 1;
            }
            start = k;
            break;
        } else {
            break;
        }
    }
    let mut out = Vec::new();
    for line in &lines[start..decl] {
        let mut t = line.trim();
        if t.starts_with("//") {
            t = t.trim_start_matches('/').trim();
        } else if t.starts_with("/*") || t.starts_with('*') || t.ends_with("*/") {
            t = t
                .trim_start_matches("/*")
                .trim_end_matches("*/")
                .trim_start_matches('*')
                .trim();
        }
        if !t.is_empty() {
            out.push(t.to_string());
        }
    }
    out.join(" ")
}

pub(super) fn signature(lines: &[&str], decl: usize) -> String {
    if decl >= lines.len() {
        return String::new();
    }
    let mut joined = String::new();
    for line in &lines[decl..lines.len().min(decl + 12)] {
        joined.push_str(line.trim());
        joined.push(' ');
        if joined.contains('{') || joined.contains(';') {
            break;
        }
    }
    let cut = joined.find(['{', ';']).unwrap_or(joined.len());
    let text = joined[..cut]
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if text.chars().count() > 180 {
        format!("{}...", text.chars().take(177).collect::<String>())
    } else {
        text
    }
}

pub(super) fn symbol_completions(file: &str, code: &str) -> Vec<Completion> {
    let lines: Vec<&str> = code.lines().collect();
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for symbol in symbols::scan(code) {
        if symbol.name.is_empty() || !seen.insert(symbol.name.clone()) {
            continue;
        }
        let decl = symbol
            .line
            .saturating_sub(1)
            .min(lines.len().saturating_sub(1));
        let sig = signature(&lines, decl);
        let doc = doc_comment(&lines, decl);
        let kind = if symbol.is_type {
            Kind::Type
        } else {
            Kind::Function
        };
        let description = if doc.is_empty() {
            format!(
                "{} in {file}",
                if symbol.is_type {
                    "Class/type"
                } else {
                    "Function"
                }
            )
        } else {
            doc
        };
        out.push(Completion::new(&symbol.name, kind, &sig, &description, 0));
    }
    // Plain identifiers such as variables and parameters are useful completions too.
    let stripped = symbols::strip(code);
    let bytes = stripped.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
            let start = i;
            i += 1;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &stripped[start..i];
            if word.len() > 1 && !is_keyword(word) && seen.insert(word.to_string()) {
                out.push(Completion::new(
                    word,
                    Kind::Value,
                    word,
                    &format!("Identifier in {file}"),
                    0,
                ));
            }
        } else {
            i += 1;
        }
    }
    out
}
