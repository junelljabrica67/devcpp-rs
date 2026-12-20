//! Completion item kinds and the item type shown in the popup.

/// Enumeration for Kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Keyword,
    Function,
    Type,
    Value,
    Directive,
    Header,
    Macro,
}

impl Kind {
    /// Returns a short glyph for a completion kind.
    pub fn glyph(self) -> &'static str {
        match self {
            Kind::Keyword => "K",
            Kind::Function => "ƒ",
            Kind::Type => "◆",
            Kind::Value => "▪",
            Kind::Directive => "P",
            Kind::Header => "H",
            Kind::Macro => "M",
        }
    }

    /// Returns a human-readable label for a completion kind.
    pub fn label(self) -> &'static str {
        match self {
            Kind::Keyword => "keyword",
            Kind::Function => "function",
            Kind::Type => "type",
            Kind::Value => "identifier",
            Kind::Directive => "directive",
            Kind::Header => "header",
            Kind::Macro => "macro",
        }
    }
}

/// Data structure for Completion.
#[derive(Clone, Debug)]
pub struct Completion {
    pub label: String,
    pub insert: String,
    pub cursor_back: usize,
    pub kind: Kind,
    pub signature: String,
    pub description: String,
    pub(super) rank: u8,
}

impl Completion {
    pub(super) fn new(
        label: &str,
        kind: Kind,
        signature: &str,
        description: &str,
        rank: u8,
    ) -> Completion {
        let function = kind == Kind::Function;
        Completion {
            label: label.to_string(),
            insert: if function {
                format!("{label}()")
            } else {
                label.to_string()
            },
            cursor_back: usize::from(function),
            kind,
            signature: if signature.is_empty() {
                label.to_string()
            } else {
                signature.to_string()
            },
            description: description.to_string(),
            rank,
        }
    }
}
