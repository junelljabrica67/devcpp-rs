//! A light scan for classes and functions, used by the class browser.

/// Data structure for Symbol.
#[derive(Debug, PartialEq)]
pub struct Symbol {
    pub name: String,
    pub line: usize,
    pub is_type: bool,
    pub depth: usize,
}

/// Blanks comments, strings and preprocessor lines, keeping the line breaks.
pub(crate) fn strip(code: &str) -> String {
    let mut out = String::with_capacity(code.len());
    let mut chars = code.chars().peekable();
    let mut line_start = true;
    while let Some(c) = chars.next() {
        match c {
            '#' if line_start => {
                let mut last = ' ';
                for d in chars.by_ref() {
                    if d == '\n' {
                        out.push('\n');
                        if last != '\\' {
                            break;
                        }
                    }
                    last = d;
                }
                continue;
            }
            '/' if chars.peek() == Some(&'/') => {
                for d in chars.by_ref() {
                    if d == '\n' {
                        out.push('\n');
                        break;
                    }
                }
                line_start = true;
                continue;
            }
            '/' if chars.peek() == Some(&'*') => {
                chars.next();
                let mut last = ' ';
                for d in chars.by_ref() {
                    if d == '\n' {
                        out.push('\n');
                    }
                    if last == '*' && d == '/' {
                        break;
                    }
                    last = d;
                }
                out.push(' ');
                continue;
            }
            '"' | '\'' => {
                while let Some(d) = chars.next() {
                    if d == '\\' {
                        chars.next();
                    } else if d == c || d == '\n' {
                        if d == '\n' {
                            out.push('\n');
                        }
                        break;
                    }
                }
                out.push(' ');
            }
            _ => out.push(c),
        }
        line_start = c == '\n' || (line_start && c.is_whitespace());
    }
    out
}

fn name_of(head: &str) -> Option<(String, bool)> {
    let words: Vec<&str> = head.split_whitespace().collect();
    if let Some(i) = words
        .iter()
        .position(|w| matches!(*w, "class" | "struct" | "namespace" | "union" | "enum"))
    {
        if !head.contains('(') {
            let name = words[i + 1..].iter().find(|w| **w != "class")?;
            return Some((name.split(':').next()?.to_string(), true)).filter(|n| !n.0.is_empty());
        }
    }
    let open = head.find('(')?;
    let before = head[..open].trim_end();
    if before.contains('=') && !before.contains("operator") {
        return None;
    }
    let name = before
        .rsplit(|c: char| !(c.is_alphanumeric() || c == '_' || c == ':' || c == '~'))
        .next()?;
    if name.is_empty() || matches!(name, "if" | "for" | "while" | "switch" | "catch" | "return") {
        return None;
    }
    Some((name.trim_start_matches(':').to_string(), false))
}

/// Scans source text for class, function and variable symbols.
pub fn scan(code: &str) -> Vec<Symbol> {
    let mut found = Vec::new();
    let mut head = String::new();
    let mut head_line = 1;
    let mut line = 1;
    let mut blocks: Vec<bool> = Vec::new(); // true: a class or namespace
    for c in strip(code).chars() {
        match c {
            '{' => {
                let inside_types = blocks.iter().all(|t| *t);
                let symbol = if inside_types { name_of(&head) } else { None };
                let is_type =
                    symbol.as_ref().is_some_and(|s| s.1) || head.trim().starts_with("extern");
                if let Some((name, t)) = symbol {
                    found.push(Symbol {
                        name,
                        line: head_line,
                        is_type: t,
                        depth: blocks.len(),
                    });
                }
                blocks.push(is_type);
                head.clear();
            }
            '}' => {
                blocks.pop();
                head.clear();
            }
            ';' => head.clear(),
            _ => {
                if c == '\n' {
                    line += 1;
                }
                if head.trim().is_empty() && !c.is_whitespace() {
                    head.clear();
                    head_line = line;
                }
                head.push(c);
                if matches!(head.trim(), "public:" | "private:" | "protected:") {
                    head.clear();
                }
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_classes_and_functions() {
        let code = "#include <x>\n// int no() {\nclass A : public B {\npublic:\n  void f() { if (1) {} }\n};\nint A::g(int a)\n{\n  return \"{\"[0];\n}\n";
        let s: Vec<_> = scan(code)
            .into_iter()
            .map(|s| (s.name, s.line, s.depth))
            .collect();
        assert_eq!(
            s,
            [
                ("A".to_string(), 3, 0),
                ("f".to_string(), 5, 1),
                ("A::g".to_string(), 7, 0)
            ]
        );
    }
}
