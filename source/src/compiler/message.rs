//! Compiler diagnostics: types and gcc output parsing.

use super::*;

/// Enumeration for Severity.
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Severity {
    Error,
    Warning,
    Note,
}

/// Data structure for Message.
#[derive(Debug, PartialEq, Clone)]
pub struct Message {
    pub file: PathBuf,
    pub line: usize,
    pub col: usize,
    pub span: usize,
    pub severity: Severity,
    pub text: String,
}

/// Data structure for Outcome.
pub struct Outcome {
    pub log: String,
    pub messages: Vec<Message>,
    pub success: bool,
    pub cancelled: bool,
}

/// Enumeration for Kind.
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Executable,
    StaticLib,
    SharedLib,
}

/// Everything needed for one build: a single file or a whole project.
pub struct Build {
    pub sources: Vec<PathBuf>,
    pub output: PathBuf,
    pub kind: Kind,
    pub cflags: Vec<String>,
    pub cxxflags: Vec<String>,
    pub ldflags: Vec<String>,
    pub syntax_only: bool,
    pub gcc: String,
    pub gxx: String,
    pub bin_dirs: Vec<String>,
}

/// Reads one "file:line:col: kind: message" line of compiler output.
pub fn parse_message(line: &str) -> Option<Message> {
    let mut p = line.splitn(4, ':');
    let file = p.next()?;
    let line = p.next()?.parse().ok()?;
    let col = p.next()?.parse().ok()?;
    let rest = p.next()?.trim();
    let (kind, text) = rest.split_once(':')?;
    let kind = kind.trim();
    let severity = match kind {
        "error" | "fatal error" => Severity::Error,
        "warning" => Severity::Warning,
        "note" => Severity::Note,
        _ if kind.ends_with("error") => Severity::Error,
        _ if kind.ends_with("warning") => Severity::Warning,
        _ => return None,
    };
    Some(Message {
        file: file.into(),
        line,
        col,
        span: 1,
        severity,
        text: text.trim().to_string(),
    })
}

/// Reads the `^~~~` marker below a GCC diagnostic to find the bad token span.
pub(super) fn caret_span(lines: &[&str], at: usize) -> usize {
    for line in lines.iter().skip(at + 1).take(6) {
        if parse_message(line).is_some() {
            break;
        }
        let Some((_, after)) = line.split_once('|') else {
            continue;
        };
        let Some(pos) = after.find(['^', '~']) else {
            continue;
        };
        return after[pos..]
            .chars()
            .take_while(|&c| c == '^' || c == '~')
            .count()
            .max(1);
    }
    1
}
