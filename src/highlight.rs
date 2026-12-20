//! Small C/C++ syntax highlighter driven by the colors chosen in Editor Options.
use crate::model::{opaque, Rgba};
use crate::settings::Settings;
use eframe::egui::{self, text::LayoutJob, Color32, FontId, Stroke, TextFormat};
use std::sync::atomic::{AtomicBool, Ordering};

static BOLD_FAMILY: AtomicBool = AtomicBool::new(false);
static FONTS_INSTALLED: AtomicBool = AtomicBool::new(false);
static FONT_FAMILIES: std::sync::Mutex<Option<(String, String, String)>> =
    std::sync::Mutex::new(None);

/// Loads a system font file for the requested family and style using
/// fontconfig, falling back to nothing when the file cannot be read.
fn load_font(family: &str, bold: bool) -> Option<egui::FontData> {
    let family = family.trim();
    if family.is_empty() {
        return None;
    }
    let pattern = format!("{family}:style={}", if bold { "Bold" } else { "Regular" });
    let output = std::process::Command::new("fc-match")
        .args(["-f", "%{file}\n", &pattern])
        .output()
        .ok()?;
    let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if path.is_empty() {
        return None;
    }
    std::fs::read(path).ok().map(egui::FontData::from_owned)
}

/// Registers the editor and gutter fonts chosen in Editor Options (plus a
/// matching bold family for syntax elements and gutter numbers), and the
/// autocomplete popup font family.
pub fn install_fonts(ctx: &egui::Context, editor_family: &str, gutter_family: &str) {
    let popup = FONT_FAMILIES
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|(_, _, p)| p.clone()))
        .unwrap_or_else(|| "Consolas".to_string());
    install_all_fonts(ctx, editor_family, gutter_family, &popup);
    FONT_EPOCH.fetch_add(1, Ordering::Relaxed);
}

/// Registers a system font for the completion popup, keeping the currently
/// installed editor/gutter fonts. No-op when the family is already active.
pub fn install_popup_font(ctx: &egui::Context, popup_family: &str) {
    let family = popup_family.trim();
    let family = if family.is_empty() {
        "Consolas"
    } else {
        family
    };
    let current = FONT_FAMILIES.lock().ok().and_then(|g| g.clone());
    if let Some((editor, gutter, old_popup)) = current {
        if old_popup == family && FONTS_INSTALLED.load(Ordering::Relaxed) {
            return;
        }
        install_all_fonts(ctx, &editor, &gutter, family);
    } else {
        install_all_fonts(ctx, "Hack", "Hack", family);
    }
    FONT_EPOCH.fetch_add(1, Ordering::Relaxed);
}

fn install_all_fonts(
    ctx: &egui::Context,
    editor_family: &str,
    gutter_family: &str,
    popup_family: &str,
) {
    if let Ok(mut g) = FONT_FAMILIES.lock() {
        *g = Some((
            editor_family.to_string(),
            gutter_family.to_string(),
            popup_family.to_string(),
        ));
    }
    let editor = load_font(editor_family, false);
    let editor_bold = load_font(editor_family, true);
    let same_gutter = gutter_family.trim() == editor_family.trim();
    let gutter = if same_gutter {
        None
    } else {
        load_font(gutter_family, false)
    };
    let gutter_bold = if same_gutter {
        None
    } else {
        load_font(gutter_family, true)
    };
    let popup = load_font(popup_family, false);

    let mut fonts = egui::FontDefinitions::default();
    let fallback = fonts
        .families
        .get(&egui::FontFamily::Monospace)
        .cloned()
        .unwrap_or_else(|| vec!["Hack".into()]);
    let popup_fallback = fonts
        .families
        .get(&egui::FontFamily::Proportional)
        .cloned()
        .unwrap_or_else(|| fallback.clone());

    let build = |fonts: &mut egui::FontDefinitions,
                 first: Option<(&str, &Option<egui::FontData>)>,
                 extra: Option<(&str, &Option<egui::FontData>)>|
     -> Vec<String> {
        let mut names = Vec::new();
        for (key, data) in [first, extra].into_iter().flatten() {
            if let Some(data) = data {
                // Each font file is stored once, however many families use it.
                if !fonts.font_data.contains_key(key) {
                    fonts.font_data.insert(key.into(), data.clone());
                }
                names.push(key.to_string());
            }
        }
        names.extend(fallback.iter().cloned());
        names
    };

    let editor_regular = build(&mut fonts, Some(("editor-font", &editor)), None);
    let editor_bold_names = build(
        &mut fonts,
        Some(("editor-font-bold", &editor_bold)),
        Some(("editor-font", &editor)),
    );
    let (gutter_regular, gutter_bold_names) = if same_gutter {
        (editor_regular.clone(), editor_bold_names.clone())
    } else {
        let regular = build(&mut fonts, Some(("gutter-font", &gutter)), None);
        let bold = build(
            &mut fonts,
            Some(("gutter-font-bold", &gutter_bold)),
            Some(("gutter-font", &gutter)),
        );
        (regular, bold)
    };
    let bold_loaded = editor_bold.is_some();
    let mono_bold_names = if bold_loaded {
        build(
            &mut fonts,
            Some(("editor-font-bold", &editor_bold)),
            Some(("editor-font", &editor)),
        )
    } else {
        fallback.clone()
    };
    let mut popup_names = Vec::new();
    if let Some(data) = popup {
        fonts.font_data.insert("popup-font".into(), data);
        popup_names.push("popup-font".to_string());
    }
    popup_names.extend(popup_fallback);

    fonts
        .families
        .insert(egui::FontFamily::Name("editor-mono".into()), editor_regular);
    fonts.families.insert(
        egui::FontFamily::Name("editor-mono-bold".into()),
        editor_bold_names,
    );
    fonts
        .families
        .insert(egui::FontFamily::Name("gutter-mono".into()), gutter_regular);
    fonts.families.insert(
        egui::FontFamily::Name("gutter-mono-bold".into()),
        gutter_bold_names,
    );
    fonts.families.insert(
        egui::FontFamily::Name("monospace-bold".into()),
        mono_bold_names,
    );
    fonts
        .families
        .insert(egui::FontFamily::Name("popup-font".into()), popup_names);
    ctx.set_fonts(fonts);
    BOLD_FAMILY.store(bold_loaded, Ordering::Relaxed);
    FONTS_INSTALLED.store(true, Ordering::Relaxed);
}

/// Font id for the autocomplete popup, using the selected popup family.
pub fn popup_font(size: f32) -> FontId {
    if FONTS_INSTALLED.load(Ordering::Relaxed) {
        FontId::new(size, egui::FontFamily::Name("popup-font".into()))
    } else {
        FontId::proportional(size)
    }
}

/// Font id for editor text, using the family selected in Editor Options.
pub fn editor_font(size: f32) -> FontId {
    if FONTS_INSTALLED.load(Ordering::Relaxed) {
        FontId::new(size, egui::FontFamily::Name("editor-mono".into()))
    } else {
        FontId::monospace(size)
    }
}

/// Font id for gutter line numbers, using the gutter font options.
pub fn gutter_font(size: f32) -> FontId {
    if FONTS_INSTALLED.load(Ordering::Relaxed) {
        FontId::new(size, egui::FontFamily::Name("gutter-mono".into()))
    } else {
        FontId::monospace(size)
    }
}

const KEYWORDS: &str = "alignas alignof asm auto bool break case catch char char16_t char32_t class \
const constexpr const_cast continue decltype default delete do double dynamic_cast else enum explicit \
export extern false float for friend goto if inline int long mutable namespace new noexcept nullptr \
operator private protected public register reinterpret_cast return short signed sizeof static \
static_assert static_cast struct switch template this throw true try typedef typeid typename union \
unsigned using virtual void volatile wchar_t while";

const ASM_WORDS: &str =
    "mov add sub mul div push pop call ret jmp je jne jz jnz cmp lea xor and or not \
shl shr inc dec nop int cli sti";

/// Data structure for Style.
#[derive(Clone)]
pub struct Style {
    pub color: Color32,
    pub bg: Color32,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

impl Style {
    #[cfg(test)]
    fn new(fg: [u8; 3], bg: [u8; 3], bold: bool, italic: bool, underline: bool) -> Style {
        Style::new_rgba(opaque(fg), opaque(bg), bold, italic, underline)
    }

    /// Builds a style from colors that may be translucent.
    fn new_rgba(fg: Rgba, bg: Rgba, bold: bool, italic: bool, underline: bool) -> Style {
        Style {
            color: Color32::from_rgba_unmultiplied(fg[0], fg[1], fg[2], fg[3]),
            bg: Color32::from_rgba_unmultiplied(bg[0], bg[1], bg[2], bg[3]),
            bold,
            italic,
            underline,
        }
    }
}

/// Word list as a set, built once: identifiers are looked up for every token.
fn word_set(words: &'static str) -> std::collections::HashSet<&'static str> {
    words.split_whitespace().collect()
}

fn is_keyword(word: &str) -> bool {
    static SET: std::sync::OnceLock<std::collections::HashSet<&'static str>> =
        std::sync::OnceLock::new();
    SET.get_or_init(|| word_set(KEYWORDS)).contains(word)
}

fn is_asm_word(word: &str) -> bool {
    static SET: std::sync::OnceLock<std::collections::HashSet<&'static str>> =
        std::sync::OnceLock::new();
    SET.get_or_init(|| word_set(ASM_WORDS)).contains(word)
}

static FONT_EPOCH: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Changes whenever the installed fonts change; cached text layouts made
/// with an older epoch must not be reused.
pub fn font_epoch() -> u64 {
    FONT_EPOCH.load(Ordering::Relaxed)
}

/// Colors for each element of the C/C++ syntax.
#[derive(Clone)]
pub struct Palette {
    pub text: Style,
    pub keyword: Style,
    pub preprocessor: Style,
    pub comment: Style,
    pub string: Style,
    pub character: Style,
    pub number: Style,
    pub float_: Style,
    pub hex: Style,
    pub octal: Style,
    pub assembler: Style,
    pub illegal: Style,
    pub base_bg: Color32,
}

impl Palette {
    /// A hash of every color and flag, to tell when cached layouts are stale.
    pub fn fingerprint(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        let styles = [
            &self.text,
            &self.keyword,
            &self.preprocessor,
            &self.comment,
            &self.string,
            &self.character,
            &self.number,
            &self.float_,
            &self.hex,
            &self.octal,
            &self.assembler,
            &self.illegal,
        ];
        for st in styles {
            (st.color, st.bg, st.bold, st.italic, st.underline).hash(&mut h);
        }
        self.base_bg.hash(&mut h);
        h.finish()
    }

    /// Builds editing options from current editor settings.
    pub fn from_settings(s: &Settings) -> Palette {
        let pick = |name: &str, fallback: [u8; 3]| -> Style {
            match s.element(name) {
                Some(e) => Style::new_rgba(e.fg, e.bg, e.bold, e.italic, e.underline),
                None => Style::new_rgba(opaque(fallback), s.editor_bg(), false, false, false),
            }
        };
        Palette {
            text: pick("Identifier", [0xd0, 0xd8, 0xe0]),
            keyword: pick("Reserved Word", [0xc7, 0x92, 0xea]),
            preprocessor: pick("Preprocessor", [0x9a, 0x9a, 0xd0]),
            comment: pick("Comment", [0x66, 0x6e, 0x7a]),
            string: pick("String", [0xf7, 0x9c, 0x5c]),
            character: pick("Character", [0xc3, 0xe8, 0x8d]),
            number: pick("Number", [0xf7, 0x8c, 0x6c]),
            float_: pick("Float", [0xf7, 0x8c, 0x6c]),
            hex: pick("Hexadecimal", [0xf7, 0x8c, 0x6c]),
            octal: pick("Octal", [0xf7, 0x8c, 0x6c]),
            assembler: pick("Assembler", [0xc7, 0x92, 0xea]),
            illegal: pick("Illegal Char", [0xe0, 0x40, 0x40]),
            base_bg: {
                let bg = s.editor_bg();
                Color32::from_rgba_unmultiplied(bg[0], bg[1], bg[2], bg[3])
            },
        }
    }

    /// The original built-in dark palette.
    #[cfg(test)]
    pub fn default_dark() -> Palette {
        let bg = [0x2a, 0x30, 0x33];
        Palette {
            text: Style::new([0xd0, 0xd8, 0xe0], bg, false, false, false),
            keyword: Style::new([0xc7, 0x92, 0xea], bg, false, false, false),
            preprocessor: Style::new([0x9a, 0x9a, 0xd0], bg, false, false, false),
            comment: Style::new([0x66, 0x6e, 0x7a], bg, false, false, false),
            string: Style::new([0xc3, 0xe8, 0x8d], bg, false, false, false),
            character: Style::new([0xc3, 0xe8, 0x8d], bg, false, false, false),
            number: Style::new([0xf7, 0x8c, 0x6c], bg, false, false, false),
            float_: Style::new([0xf7, 0x8c, 0x6c], bg, false, false, false),
            hex: Style::new([0xf7, 0x8c, 0x6c], bg, false, false, false),
            octal: Style::new([0xf7, 0x8c, 0x6c], bg, false, false, false),
            assembler: Style::new([0xc7, 0x92, 0xea], bg, false, false, false),
            illegal: Style::new([0xe0, 0x40, 0x40], bg, false, false, false),
            base_bg: Color32::from_rgb(bg[0], bg[1], bg[2]),
        }
    }

    fn format(&self, style: &Style, font: &FontId) -> TextFormat {
        let mut tf = TextFormat::simple(font.clone(), style.color);
        if style.bold && BOLD_FAMILY.load(Ordering::Relaxed) {
            tf.font_id = FontId::new(font.size, egui::FontFamily::Name("monospace-bold".into()));
        }
        if style.bg != self.base_bg {
            tf.background = style.bg;
        }
        tf.italics = style.italic;
        if style.underline {
            tf.underline = Stroke::new(1.0_f32, style.color);
        }
        tf
    }
}

/// Implements highlight.
#[cfg(test)]
pub fn highlight(code: &str, font: FontId) -> LayoutJob {
    highlight_with(code, font, &Palette::default_dark())
}

fn number_style<'a>(word: &str, p: &'a Palette) -> &'a Style {
    let lower = word.to_ascii_lowercase();
    if lower.starts_with("0x") {
        &p.hex
    } else if lower.contains('.') || lower.contains('e') || lower.ends_with('f') {
        &p.float_
    } else if lower.starts_with('0') && lower.len() > 1 {
        &p.octal
    } else {
        &p.number
    }
}

/// Returns the color element name used for a bare identifier or keyword.
pub fn keyword_style_name(word: &str) -> &'static str {
    if is_keyword(word) {
        "Reserved Word"
    } else if is_asm_word(word) {
        "Assembler"
    } else {
        "Identifier"
    }
}

/// Highlights source code into a layout job using the given palette.
pub fn highlight_with(code: &str, font: FontId, palette: &Palette) -> LayoutJob {
    let mut job = LayoutJob::default();
    let b = code.as_bytes();
    let mut i = 0;
    let mut line_start = true;
    let mut run: Option<(usize, &Style)> = None;
    while i < b.len() {
        let start = i;
        let c = b[i];
        let rest = &code[i..];
        let style: &Style = if rest.starts_with("//") {
            i += rest.find('\n').unwrap_or(rest.len());
            &palette.comment
        } else if let Some(rest) = rest.strip_prefix("/*") {
            i += rest.find("*/").map_or(rest.len(), |p| p + 4);
            &palette.comment
        } else if c == b'#' && line_start {
            i += rest.find('\n').unwrap_or(rest.len());
            &palette.preprocessor
        } else if c == b'"' || c == b'\'' {
            i += 1;
            while i < b.len() && b[i] != c && b[i] != b'\n' {
                i += if b[i] == b'\\' && i + 1 < b.len() {
                    2
                } else {
                    1
                };
            }
            if i < b.len() && b[i] == c {
                i += 1;
            }
            // an escape may land inside a multi-byte character
            while !code.is_char_boundary(i) {
                i += 1;
            }
            if c == b'"' {
                &palette.string
            } else {
                &palette.character
            }
        } else if c.is_ascii_digit() {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'.' || b[i] == b'_') {
                i += 1;
            }
            number_style(&code[start..i], palette)
        } else if c.is_ascii_alphabetic() || c == b'_' {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            let word = &code[start..i];
            if is_keyword(word) {
                &palette.keyword
            } else if is_asm_word(word) {
                &palette.assembler
            } else {
                &palette.text
            }
        } else {
            i += rest.chars().next().map_or(1, char::len_utf8);
            if !c.is_ascii() || c.is_ascii_control() && c != b'\n' && c != b'\r' && c != b'\t' {
                &palette.illegal
            } else {
                &palette.text
            }
        };
        let piece = &code[start..i];
        if piece.contains('\n') {
            line_start = true;
        } else if !piece.trim().is_empty() {
            line_start = false;
        }
        // Extend the current run while the style stays the same: far fewer
        // layout sections for the same picture.
        match run {
            Some((run_start, run_style)) if std::ptr::eq(run_style, style) => {
                run = Some((run_start, run_style));
            }
            Some((run_start, run_style)) => {
                job.append(
                    &code[run_start..start],
                    0.0,
                    palette.format(run_style, &font),
                );
                run = Some((start, style));
            }
            None => run = Some((start, style)),
        }
    }
    if let Some((run_start, run_style)) = run {
        job.append(&code[run_start..], 0.0, palette.format(run_style, &font));
    }
    job
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_every_character() {
        for code in [
            "int main() { /* open",
            "\"a\\é",
            "'",
            "x = \"ü\"; // ñ\n#define A 1\n",
            "/*/",
        ] {
            assert_eq!(highlight(code, FontId::monospace(14.0)).text, code);
        }
    }

    #[test]
    fn colors_are_taken_from_the_palette() {
        let mut s = Settings::defaults();
        if let Some(c) = s.colors.iter_mut().find(|c| c.name == "Comment") {
            c.fg = [0x11, 0x22, 0x33, 255];
        }
        let p = Palette::from_settings(&s);
        let job = highlight_with("// hi", FontId::monospace(12.0), &p);
        assert_eq!(
            job.sections[0].format.color,
            Color32::from_rgb(0x11, 0x22, 0x33)
        );
    }
}
