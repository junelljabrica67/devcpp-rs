//! Syntax color styles and built-in editor themes (data only).

/// One syntax-highlighting or editor-chrome color entry.
#[derive(Clone, PartialEq, Debug)]
pub struct SyntaxStyle {
    pub name: String,
    pub fg: crate::model::Rgba,
    pub bg: crate::model::Rgba,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

impl SyntaxStyle {
    /// Creates a new value with default fields.
    pub fn new(name: &str, fg: [u8; 3], bg: [u8; 3]) -> Self {
        SyntaxStyle {
            name: name.into(),
            fg: crate::model::opaque(fg),
            bg: crate::model::opaque(bg),
            bold: false,
            italic: false,
            underline: false,
        }
    }
}

/// Elements shown in Editor Options > Colors. The first twelve are the
/// original Dev-C++ syntax elements; the rest customize editor chrome that
/// the preview and editor both draw.
pub const COLOR_ELEMENTS: &[&str] = &[
    "Assembler",
    "Character",
    "Comment",
    "Float",
    "Hexadecimal",
    "Identifier",
    "Illegal Char",
    "Number",
    "Octal",
    "Preprocessor",
    "Reserved Word",
    "String",
    "Line Numbers",
    "Selection",
    "Breakpoint",
    "Error Line",
    "Active Breakpoint",
    "Matching Bracket",
    "Indent Guide",
    "Hidden Chars",
    "Fold Marker",
    "Fold Guide",
];

/// The original syntax elements (everything before the editor-chrome colors).
pub const SYNTAX_COLOR_COUNT: usize = 12;

/// Returns true when a name is one of the twelve syntax elements.
pub fn is_syntax_element(name: &str) -> bool {
    COLOR_ELEMENTS[..SYNTAX_COLOR_COUNT].contains(&name)
}

/// Returns the default colors for the given light or dark background.
pub fn default_colors(dark: bool) -> Vec<SyntaxStyle> {
    let bg = if dark {
        [0x2a, 0x30, 0x33]
    } else {
        [0xff, 0xff, 0xff]
    };
    let mut v = if dark {
        vec![
            SyntaxStyle::new("Assembler", [0xc7, 0x92, 0xea], bg),
            SyntaxStyle::new("Character", [0xc3, 0xe8, 0x8d], bg),
            SyntaxStyle::new("Comment", [0x66, 0x6e, 0x7a], bg),
            SyntaxStyle::new("Float", [0xf7, 0x8c, 0x6c], bg),
            SyntaxStyle::new("Hexadecimal", [0xf7, 0x8c, 0x6c], bg),
            SyntaxStyle::new("Identifier", [0xd0, 0xd8, 0xe0], bg),
            SyntaxStyle::new("Illegal Char", [0xe0, 0x40, 0x40], bg),
            SyntaxStyle::new("Number", [0xf7, 0x8c, 0x6c], bg),
            SyntaxStyle::new("Octal", [0xf7, 0x8c, 0x6c], bg),
            SyntaxStyle::new("Preprocessor", [0x9a, 0x9a, 0xd0], bg),
            SyntaxStyle::new("Reserved Word", [0xc7, 0x92, 0xea], bg),
            SyntaxStyle::new("String", [0xf7, 0x9c, 0x5c], bg),
            SyntaxStyle::new("Line Numbers", [0x90, 0x9c, 0xa8], bg),
            SyntaxStyle::new("Selection", [0xd0, 0xe8, 0xff], [0x3d, 0x5a, 0x80]),
            SyntaxStyle::new("Breakpoint", [0xe0, 0x40, 0x40], [0x4a, 0x2b, 0x2b]),
            SyntaxStyle::new("Error Line", [0xe0, 0x40, 0x40], [0x4a, 0x2b, 0x2b]),
            SyntaxStyle::new("Active Breakpoint", [0x30, 0x60, 0xd0], [0x2a, 0x3d, 0x60]),
            SyntaxStyle::new("Matching Bracket", [0xc0, 0x00, 0x00], [0xff, 0xff, 0xff]),
            SyntaxStyle::new("Indent Guide", [0xa8, 0xbc, 0xd0], bg),
            SyntaxStyle::new("Hidden Chars", [0x9a, 0xa8, 0xb8], bg),
            SyntaxStyle::new("Fold Marker", [0x9a, 0xa8, 0xb8], [0x3a, 0x42, 0x48]),
            SyntaxStyle::new("Fold Guide", [0x60, 0x6c, 0x78], bg),
        ]
    } else {
        vec![
            SyntaxStyle::new("Assembler", [0x00, 0x00, 0x80], bg),
            SyntaxStyle::new("Character", [0x80, 0x00, 0x80], bg),
            SyntaxStyle::new("Comment", [0x80, 0x80, 0x80], bg),
            SyntaxStyle::new("Float", [0x00, 0x00, 0xff], bg),
            SyntaxStyle::new("Hexadecimal", [0x00, 0x00, 0xff], bg),
            SyntaxStyle::new("Identifier", [0x00, 0x00, 0x00], bg),
            SyntaxStyle::new("Illegal Char", [0xff, 0x00, 0x00], bg),
            SyntaxStyle::new("Number", [0x00, 0x00, 0xff], bg),
            SyntaxStyle::new("Octal", [0x00, 0x00, 0xff], bg),
            SyntaxStyle::new("Preprocessor", [0x00, 0x00, 0x80], bg),
            SyntaxStyle::new("Reserved Word", [0x00, 0x00, 0x00], bg),
            SyntaxStyle::new("String", [0x00, 0x00, 0xff], bg),
            SyntaxStyle::new("Line Numbers", [0x60, 0x6c, 0x7a], bg),
            SyntaxStyle::new("Selection", [0x00, 0x00, 0x00], [0xad, 0xd6, 0xff]),
            SyntaxStyle::new("Breakpoint", [0xc0, 0x20, 0x20], [0xff, 0xe0, 0xe0]),
            SyntaxStyle::new("Error Line", [0xc0, 0x20, 0x20], [0xff, 0xe0, 0xe0]),
            SyntaxStyle::new("Active Breakpoint", [0x30, 0x60, 0xd0], [0xd8, 0xe6, 0xff]),
            SyntaxStyle::new("Matching Bracket", [0xc0, 0x00, 0x00], [0xff, 0xff, 0xff]),
            SyntaxStyle::new("Indent Guide", [0x60, 0x6c, 0x7a], bg),
            SyntaxStyle::new("Hidden Chars", [0x60, 0x6c, 0x78], bg),
            SyntaxStyle::new("Fold Marker", [0x60, 0x6c, 0x7a], [0xe6, 0xeb, 0xf0]),
            SyntaxStyle::new("Fold Guide", [0xb0, 0xb8, 0xc0], bg),
        ]
    };
    if dark {
        // Keywords are bold in the classic Dev-C++ look; the dark theme keeps them plain.
        if let Some(c) = v.iter_mut().find(|e| e.name == "Comment") {
            c.italic = true;
        }
    } else if let Some(c) = v.iter_mut().find(|e| e.name == "Reserved Word") {
        c.bold = true;
    }
    v
}

/// Returns the color set and whether the editor background is dark for a named theme.
pub fn theme_colors(name: &str) -> Option<(bool, Vec<SyntaxStyle>)> {
    let dark = match name {
        "Classic" => false,
        "Dark" => true,
        "Twilight" => true,
        "Monokai" => true,
        "Solarized Light" => false,
        _ => return None,
    };
    let mut v = default_colors(dark);
    match name {
        "Twilight" => {
            let bg = [0x14, 0x14, 0x14];
            let fg = [0xf8, 0xf8, 0xf2];
            for c in &mut v {
                if !is_syntax_element(&c.name) {
                    continue;
                }
                c.bg = crate::model::opaque(bg);
                c.fg = crate::model::opaque(match c.name.as_str() {
                    "Comment" => [0x5f, 0x5a, 0x60],
                    "Preprocessor" => [0x75, 0x71, 0x5b],
                    "Reserved Word" => [0xcd, 0xa8, 0x69],
                    "Number" | "Float" | "Hexadecimal" | "Octal" => [0xcf, 0x6a, 0x4c],
                    "String" => [0x8f, 0x9d, 0x6a],
                    "Character" => [0xcc, 0xc2, 0x66],
                    "Assembler" => [0x9b, 0x85, 0x9d],
                    "Illegal Char" => [0xde, 0x38, 0x43],
                    _ => fg,
                });
            }
        }
        "Monokai" => {
            let bg = [0x27, 0x28, 0x22];
            let fg = [0xf8, 0xf8, 0xf2];
            for c in &mut v {
                if !is_syntax_element(&c.name) {
                    continue;
                }
                c.bg = crate::model::opaque(bg);
                c.fg = crate::model::opaque(match c.name.as_str() {
                    "Comment" => [0x75, 0x71, 0x5e],
                    "Preprocessor" => [0xf9, 0x26, 0x72],
                    "Reserved Word" => [0xf9, 0x26, 0x72],
                    "Number" | "Float" | "Hexadecimal" | "Octal" => [0xae, 0x81, 0xff],
                    "String" => [0xe6, 0xdb, 0x74],
                    "Character" => [0xe6, 0xdb, 0x74],
                    "Assembler" => [0x66, 0xd9, 0xef],
                    "Illegal Char" => [0xf9, 0x26, 0x72],
                    _ => fg,
                });
                if c.name == "Comment" {
                    c.italic = true;
                }
            }
        }
        "Solarized Light" => {
            let bg = [0xfd, 0xf6, 0xe3];
            let fg = [0x65, 0x7b, 0x83];
            for c in &mut v {
                if !is_syntax_element(&c.name) {
                    continue;
                }
                c.bg = crate::model::opaque(bg);
                c.fg = crate::model::opaque(match c.name.as_str() {
                    "Comment" => [0x93, 0xa1, 0xa1],
                    "Preprocessor" => [0xcb, 0x4b, 0x16],
                    "Reserved Word" => [0x85, 0x99, 0x00],
                    "Number" | "Float" | "Hexadecimal" | "Octal" => [0xd3, 0x36, 0x82],
                    "String" => [0x2a, 0xa1, 0x98],
                    "Character" => [0x2a, 0xa1, 0x98],
                    "Assembler" => [0x6c, 0x71, 0xc4],
                    "Illegal Char" => [0xdc, 0x32, 0x2f],
                    _ => fg,
                });
                if c.name == "Comment" {
                    c.italic = true;
                }
            }
        }
        _ => {}
    }
    Some((dark, v))
}

pub const THEMES: &[&str] = &["Classic", "Dark", "Twilight", "Monokai", "Solarized Light"];

/// Backwards-compatible name used by the options UI and tests.
pub type ElementColor = SyntaxStyle;
