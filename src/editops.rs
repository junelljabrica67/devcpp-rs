//! Editor behaviors controlled by Editor Options > General and Completion.
use crate::settings::Settings;

/// Data structure for EditOptions.
#[derive(Clone)]
pub struct EditOptions {
    pub auto_indent: bool,
    pub indent_braces: bool,
    pub use_tab_char: bool,
    pub tab_size: u32,
    pub complete_braces: bool,
    pub complete_parens: bool,
    pub complete_includes: bool,
    pub complete_brackets: bool,
    pub complete_multiline_comments: bool,
    pub complete_single_quotes: bool,
    pub complete_double_quotes: bool,
    pub delete_closing: bool,
}

impl EditOptions {
    /// Builds editing options from current editor settings.
    pub fn from_settings(s: &Settings) -> Self {
        EditOptions {
            auto_indent: s.auto_indent,
            indent_braces: s.indent_braces,
            use_tab_char: s.use_tab_char,
            tab_size: s.tab_size.max(1),
            complete_braces: s.complete_braces,
            complete_parens: s.complete_parens,
            complete_includes: s.complete_includes,
            complete_brackets: s.complete_brackets,
            complete_multiline_comments: s.complete_multiline_comments,
            complete_single_quotes: s.complete_single_quotes,
            complete_double_quotes: s.complete_double_quotes,
            delete_closing: s.delete_closing,
        }
    }

    fn indent_unit(&self) -> String {
        if self.use_tab_char {
            "\t".to_string()
        } else {
            " ".repeat(self.tab_size as usize)
        }
    }
}

/// Data structure for EditResult.
pub struct EditResult {
    pub changed: bool,
    pub text: String,
    pub cursor: Option<usize>,
}

fn closing_for(open: char, opt: &EditOptions) -> Option<char> {
    match open {
        '{' if opt.complete_braces => Some('}'),
        '(' if opt.complete_parens => Some(')'),
        '[' if opt.complete_brackets => Some(']'),
        quote @ '\'' if opt.complete_single_quotes => Some(quote),
        quote @ '"' if opt.complete_double_quotes => Some(quote),
        _ => None,
    }
}

fn in_include_line(chars: &[char], at: usize) -> bool {
    let start = chars[..at]
        .iter()
        .rposition(|&c| c == '\n')
        .map_or(0, |i| i + 1);
    let line: String = chars[start..at].iter().collect();
    line.trim_start().starts_with("#include")
}

fn indent_before(chars: &[char], at: usize) -> String {
    let start = chars[..at]
        .iter()
        .rposition(|&c| c == '\n')
        .map_or(0, |i| i + 1);
    let mut indent = String::new();
    for &c in &chars[start..at] {
        if c == ' ' || c == '\t' {
            indent.push(c);
        } else {
            break;
        }
    }
    indent
}

/// Applies automatic indentation and character pair completion to one edit.
/// `cursor_after` is the character index of the caret after the edit.
pub fn process(old: &str, new: &str, cursor_after: usize, opt: &EditOptions) -> EditResult {
    let unchanged = || EditResult {
        changed: false,
        text: new.to_string(),
        cursor: None,
    };
    let o: Vec<char> = old.chars().collect();
    let n: Vec<char> = new.chars().collect();
    let cursor = cursor_after.min(n.len());

    // Typing a closing delimiter right before an existing matching delimiter
    // just moves the caret past it instead of inserting a duplicate.
    if n.len() == o.len() + 1 && cursor > 0 && cursor <= n.len() {
        let idx = cursor - 1;
        if n[..idx] == o[..idx] && n[idx + 1..] == o[idx..] {
            let ch = n[idx];
            let skip = match ch {
                ')' => opt.complete_parens,
                '}' => opt.complete_braces,
                ']' => opt.complete_brackets,
                '"' => opt.complete_double_quotes,
                '\'' => opt.complete_single_quotes,
                '>' => opt.complete_includes && in_include_line(&o, idx),
                _ => false,
            };
            if skip && o.get(idx) == Some(&ch) {
                return EditResult {
                    changed: true,
                    text: old.to_string(),
                    cursor: Some(cursor),
                };
            }
        }
    }

    let mut pre = 0usize;
    while pre < o.len() && pre < n.len() && o[pre] == n[pre] {
        pre += 1;
    }
    let mut suf = 0usize;
    while suf < o.len() - pre && suf < n.len() - pre && o[o.len() - 1 - suf] == n[n.len() - 1 - suf]
    {
        suf += 1;
    }
    let removed = &o[pre..o.len() - suf];
    let inserted = &n[pre..n.len() - suf];

    if removed.is_empty() && inserted.len() == 1 {
        let ch = inserted[0];
        if ch == '\n'
            && opt.complete_includes
            && cursor > 0
            && cursor < n.len()
            && n[cursor] == '>'
            && n[cursor - 1] == '\n'
            && in_include_line(&o, pre)
        {
            // Keep the auto-inserted `>` with the #include line instead of
            // leaving it on the new line.
            let mut out = n.clone();
            out.swap(cursor - 1, cursor);
            return EditResult {
                changed: true,
                text: out.iter().collect(),
                cursor: Some(cursor + 1),
            };
        }
        if ch == '\n' && opt.auto_indent {
            let line_end = pre;
            let line_start = o[..line_end]
                .iter()
                .rposition(|&c| c == '\n')
                .map_or(0, |i| i + 1);
            let mut indent = indent_before(&o, line_end);
            let unit = opt.indent_unit();
            let trimmed_end = o[line_start..line_end]
                .iter()
                .rposition(|&c| c != ' ' && c != '\t')
                .map(|i| o[line_start + i]);
            if opt.indent_braces && trimmed_end == Some('{') {
                indent.push_str(&unit);
            }
            if opt.indent_braces && cursor < n.len() && n[cursor] == '}' && indent.ends_with(&unit)
            {
                let keep = indent.len() - unit.len();
                indent.truncate(keep);
            }
            if indent.is_empty() {
                return unchanged();
            }
            let mut out = Vec::with_capacity(n.len() + indent.chars().count());
            out.extend_from_slice(&n[..cursor]);
            let indent_chars: Vec<char> = indent.chars().collect();
            out.extend_from_slice(&indent_chars);
            out.extend_from_slice(&n[cursor..]);
            return EditResult {
                changed: true,
                text: out.iter().collect(),
                cursor: Some(cursor + indent_chars.len()),
            };
        }
        if ch == '*'
            && opt.complete_multiline_comments
            && pre > 0
            && n[pre - 1] == '/'
            && n.get(cursor) != Some(&'/')
        {
            let mut out = n.clone();
            out.insert(cursor, '*');
            out.insert(cursor + 1, '/');
            return EditResult {
                changed: true,
                text: out.iter().collect(),
                cursor: Some(cursor),
            };
        }
        let closing = if ch == '<' {
            if opt.complete_includes && in_include_line(&n, pre) {
                Some('>')
            } else {
                None
            }
        } else {
            closing_for(ch, opt)
        };
        if let Some(close) = closing {
            let escaped = (ch == '\'' || ch == '"') && pre > 0 && n[pre - 1] == '\\';
            let already = n.get(cursor) == Some(&close);
            if !escaped && !already && pre + 1 == cursor {
                let mut out = n.clone();
                out.insert(cursor, close);
                return EditResult {
                    changed: true,
                    text: out.iter().collect(),
                    cursor: Some(cursor),
                };
            }
        }
        return unchanged();
    }

    if inserted.is_empty() && removed.len() == 1 && opt.delete_closing {
        let del = removed[0];
        let close = match del {
            '{' => Some('}'),
            '(' => Some(')'),
            '[' => Some(']'),
            quote @ '\'' => Some(quote),
            quote @ '"' => Some(quote),
            _ => None,
        };
        if let Some(close) = close {
            if pre < n.len() && n[pre] == close {
                let mut out = n.clone();
                out.remove(pre);
                return EditResult {
                    changed: true,
                    text: out.iter().collect(),
                    cursor: Some(pre),
                };
            }
        }
    }
    unchanged()
}

/// Removes trailing spaces and tabs from every line.
pub fn trim_trailing(text: &str) -> String {
    text.split('\n')
        .map(|line| line.trim_end_matches([' ', '\t']))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Current UNIX timestamp and a formatted local timestamp (YYYYMMDD_HHMMSS).
pub fn timestamps_now() -> (u64, String) {
    let unix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    let t = unix as libc::time_t;
    unsafe {
        libc::localtime_r(&t, &mut tm);
    }
    let formatted = format!(
        "{:04}{:02}{:02}_{:02}{:02}{:02}",
        tm.tm_year + 1900,
        tm.tm_mon + 1,
        tm.tm_mday,
        tm.tm_hour,
        tm.tm_min,
        tm.tm_sec
    );
    (unix, formatted)
}

/// File name used by Editor Options > Autosave > Filenames.
pub fn autosave_name(original: &str, naming: usize, unix_ts: u64, formatted: &str) -> String {
    match naming {
        1 => format!("{original}.{unix_ts}"),
        2 => {
            let path = std::path::Path::new(original);
            let stem = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or(original);
            let ext = path.extension().and_then(|s| s.to_str());
            match ext {
                Some(ext) => format!("{stem}_{formatted}.{ext}"),
                None => format!("{stem}_{formatted}"),
            }
        }
        _ => original.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts() -> EditOptions {
        let mut s = Settings::defaults();
        s.auto_indent = true;
        s.indent_braces = true;
        s.use_tab_char = true;
        s.delete_closing = true;
        EditOptions::from_settings(&s)
    }

    #[test]
    fn auto_indent_after_brace() {
        let o = opts();
        let r = process("int main() {", "int main() {\n", 14, &o);
        assert!(r.changed);
        assert_eq!(r.text, "int main() {\n\t");
        assert_eq!(r.cursor, Some(14));
    }

    #[test]
    fn outdents_before_closing_brace() {
        let o = opts();
        // Enter pressed right before an existing closing brace: no extra indent is added.
        let old = "int main() {\n\t}";
        let new = "int main() {\n\t\n}";
        let r = process(old, new, 15, &o);
        assert!(!r.changed);
        assert_eq!(r.text, new);
        // A line ending in '{' gets one more indent unit.
        let old = "if (x) {";
        let new = "if (x) {\n";
        let r = process(old, new, 9, &o);
        assert_eq!(r.text, "if (x) {\n\t");
        assert_eq!(r.cursor, Some(10));
    }

    #[test]
    fn completes_pairs_and_deletes_them() {
        let o = opts();
        let r = process("", "{", 1, &o);
        assert_eq!(r.text, "{}");
        assert_eq!(r.cursor, Some(1));
        let r = process("", "\"", 1, &o);
        assert_eq!(r.text, "\"\"");
        let r = process("{}", "}", 0, &o);
        assert_eq!(r.text, "");
        assert_eq!(r.cursor, Some(0));
    }

    #[test]
    fn skips_over_closing_delimiters() {
        let o = opts();
        // Typing over an auto-inserted closer moves past it without duplicating.
        let r = process("()", "())", 2, &o);
        assert!(r.changed);
        assert_eq!(r.text, "()");
        assert_eq!(r.cursor, Some(2));
        let r = process("\"\"", "\"\"\"", 2, &o);
        assert_eq!(r.text, "\"\"");
        assert_eq!(r.cursor, Some(2));
        let r = process("int main() {}", "int main() {}}", 13, &o);
        assert_eq!(r.text, "int main() {}");
        assert_eq!(r.cursor, Some(13));
        let r = process("#include <>", "#include <>>", 11, &o);
        assert_eq!(r.text, "#include <>");
        assert_eq!(r.cursor, Some(11));
    }

    #[test]
    fn completes_include_angle_brackets() {
        let o = opts();
        let old = "#include ";
        let new = "#include <";
        let r = process(old, new, 10, &o);
        assert_eq!(r.text, "#include <>");
        // Pressing Enter inside the auto-closed include keeps `>` on the line.
        let r = process("#include <>", "#include <\n>", 11, &o);
        assert!(r.changed);
        assert_eq!(r.text, "#include <>\n");
        assert_eq!(r.cursor, Some(12));
        // comparisons do not get completed
        let r = process("if (", "if (<", 5, &o);
        assert!(!r.changed);
    }

    #[test]
    fn trims_and_names_autosave_files() {
        assert_eq!(trim_trailing("a  \nb\t\n"), "a\nb\n");
        assert_eq!(autosave_name("main.cpp", 0, 100, "x"), "main.cpp");
        assert_eq!(autosave_name("main.cpp", 1, 100, "x"), "main.cpp.100");
        assert_eq!(autosave_name("main.cpp", 2, 100, "2026"), "main_2026.cpp");
    }
}
