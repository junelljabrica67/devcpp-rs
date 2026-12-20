//! Works out what is being completed at the caret (include, member, word).

use super::*;

/// Enumeration for IncludeDelim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IncludeDelim {
    Angle,
    Quote,
}

/// Enumeration for ContextKind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextKind {
    Normal,
    Directive,
    Header { delim: IncludeDelim, open: bool },
}

/// Data structure for CompletionContext.
#[derive(Clone, Debug)]
pub struct CompletionContext {
    pub start: usize,
    pub prefix: String,
    pub kind: ContextKind,
}

/// Detects whether the cursor is completing a normal identifier, a
/// preprocessor directive, or a header name inside `#include`.
pub fn context_at(text: &str, at: usize) -> CompletionContext {
    let chars: Vec<char> = text.chars().collect();
    let at = at.min(chars.len());
    let line_start = chars[..at]
        .iter()
        .rposition(|&c| c == '\n')
        .map_or(0, |i| i + 1);
    let line = &chars[line_start..at];
    let indent = line.iter().take_while(|&&c| c == ' ' || c == '\t').count();
    if line.get(indent) == Some(&'#') {
        let rest = &line[indent + 1..];
        if !rest.iter().any(|c| c.is_whitespace()) {
            let prefix: String = rest.iter().collect();
            if prefix.chars().all(|c| c.is_alphanumeric() || c == '_') {
                return CompletionContext {
                    start: line_start + indent + 1,
                    prefix,
                    kind: ContextKind::Directive,
                };
            }
        } else {
            let dir_end = rest
                .iter()
                .position(|c| c.is_whitespace())
                .unwrap_or(rest.len());
            let directive: String = rest[..dir_end].iter().collect();
            if directive == "include" || directive == "include_next" {
                let after = &rest[dir_end..];
                let ws_end = after.iter().take_while(|&&c| c == ' ' || c == '\t').count();
                let after_ws = &after[ws_end..];
                if let Some(&first) = after_ws.first() {
                    if first == '<' || first == '"' {
                        let close = if first == '<' { '>' } else { '"' };
                        if !after_ws[1..].contains(&close) {
                            let prefix: String = after_ws[1..].iter().collect();
                            let start = line_start + indent + 1 + dir_end + ws_end + 1;
                            let delim = if first == '"' {
                                IncludeDelim::Quote
                            } else {
                                IncludeDelim::Angle
                            };
                            return CompletionContext {
                                start,
                                prefix,
                                kind: ContextKind::Header { delim, open: true },
                            };
                        }
                    } else if after_ws
                        .iter()
                        .all(|c| c.is_alphanumeric() || matches!(c, '_' | '.' | '/' | '-'))
                    {
                        let prefix: String = after_ws.iter().collect();
                        let start = at - prefix.chars().count();
                        return CompletionContext {
                            start,
                            prefix,
                            kind: ContextKind::Header {
                                delim: IncludeDelim::Angle,
                                open: false,
                            },
                        };
                    }
                } else if after.iter().all(|&c| c == ' ' || c == '\t') {
                    return CompletionContext {
                        start: at,
                        prefix: String::new(),
                        kind: ContextKind::Header {
                            delim: IncludeDelim::Angle,
                            open: false,
                        },
                    };
                }
            }
        }
    }
    let (start, prefix) = identifier_before(text, at);
    CompletionContext {
        start,
        prefix,
        kind: ContextKind::Normal,
    }
}
