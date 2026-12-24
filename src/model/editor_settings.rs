//! Editor and environment settings data structures (no file I/O).

use crate::model::color::{opaque, Rgba};
use crate::model::syntax_style::{default_colors, is_syntax_element, theme_colors, ElementColor};
use crate::model::theme::ThemeSettings;

/// Data structure for CompilerSet.
#[derive(Clone, PartialEq, Debug)]
pub struct CompilerSet {
    pub name: String,
    pub standard: String,
    pub compiler_flags: String,
    pub linker_flags: String,
    pub binary_dirs: String,
    pub library_dirs: String,
    pub c_includes: String,
    pub cpp_includes: String,
    pub march: String,
    pub mtune: String,
    pub pointer_width: String,
    pub gcc_program: String,
    pub gxx_program: String,
    pub make_program: String,
    pub gdb_program: String,
    pub windres_program: String,
    pub gprof_program: String,
}

impl CompilerSet {
    /// Creates a new value with default fields.
    pub fn new(name: impl Into<String>) -> Self {
        CompilerSet {
            name: name.into(),
            standard: String::new(),
            compiler_flags: "-Wall".into(),
            linker_flags: String::new(),
            binary_dirs: String::new(),
            library_dirs: String::new(),
            c_includes: String::new(),
            cpp_includes: String::new(),
            march: String::new(),
            mtune: String::new(),
            pointer_width: String::new(),
            gcc_program: "gcc".into(),
            gxx_program: "g++".into(),
            make_program: "make".into(),
            gdb_program: "gdb".into(),
            windres_program: "windres".into(),
            gprof_program: "gprof".into(),
        }
    }
}

/// Data structure for CustomTool.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct CustomTool {
    pub name: String,
    pub command: String,
    pub arguments: String,
    pub workdir: String,
}

/// One code snippet in Editor Options > Snippets.
#[derive(Clone, PartialEq, Debug)]
pub struct Snippet {
    pub menu_text: String,
    pub section: u32,
    pub description: String,
    pub code: String,
}

impl Snippet {
    /// Creates a new value with default fields.
    pub fn new(menu_text: &str, section: u32, description: &str, code: &str) -> Self {
        Snippet {
            menu_text: menu_text.into(),
            section,
            description: description.into(),
            code: code.into(),
        }
    }
}

/// One user-defined autocomplete entry in Editor Options > Completion.
/// `insert` may contain `$0` to place the caret after insertion; when empty
/// the label itself is inserted.
#[derive(Clone, PartialEq, Debug)]
pub struct CustomCompletion {
    pub label: String,
    pub insert: String,
    pub description: String,
    pub kind: String,
}

impl CustomCompletion {
    /// Creates a new value with default fields.
    pub fn new(label: &str, insert: &str, description: &str, kind: &str) -> Self {
        CustomCompletion {
            label: label.into(),
            insert: insert.into(),
            description: description.into(),
            kind: kind.into(),
        }
    }
}

/// A named user-saved editor color theme from Editor Options > Colors.
#[derive(Clone, PartialEq, Debug)]
pub struct SavedTheme {
    pub name: String,
    pub colors: Vec<ElementColor>,
}

impl SavedTheme {
    /// Creates a named theme from a color list.
    pub fn new(name: impl Into<String>, colors: Vec<ElementColor>) -> Self {
        SavedTheme {
            name: name.into(),
            colors,
        }
    }
}

/// Built-in code snippets for the Snippets tab.
pub fn default_snippets() -> Vec<Snippet> {
    vec![
        Snippet::new("MessageBox", 1, "Win32 MessageBox", "MessageBox(*/*, \"Hello\", \"Caption\", MB_OK);"),
        Snippet::new("WinMain", 1, "Win32 Main Function",
            "int WINAPI WinMain(HINSTANCE hInstance, HINSTANCE hPrevInstance, LPSTR lpCmdLine, int nCmdShow)\n{\n\t\n\treturn 0;\n}\n"),
        Snippet::new("Main Window Proc", 1, "Win32 Main Proc Function",
            "LRESULT CALLBACK MainWndProc(HWND hwnd, UINT msg, WPARAM wParam, LPARAM lParam)\n{\n\tswitch (msg)\n\t{\n\t\tcase WM_DESTROY:\n\t\t\tPostQuitMessage(0);\n\t\t\tbreak;\n\t\tdefault:\n\t\t\treturn DefWindowProc(hwnd, msg, wParam, lParam);\n\t}\n\treturn 0;\n}\n"),
        Snippet::new("Child Window Proc", 1, "Win32 Child Proc Function",
            "LRESULT CALLBACK ChildWndProc(HWND hwnd, UINT msg, WPARAM wParam, LPARAM lParam)\n{\n\tswitch (msg)\n\t{\n\t\tcase WM_DESTROY:\n\t\t\tbreak;\n\t\tdefault:\n\t\t\treturn DefWindowProc(hwnd, msg, wParam, lParam);\n\t}\n\treturn 0;\n}\n"),
        Snippet::new("for()", 2, "for loop", "for (int i = 0; i < count; i++)\n{\n\t\n}"),
        Snippet::new("while()", 2, "while loop", "while (condition)\n{\n\t\n}"),
    ]
}

/// File type checkboxes on Environment Options > File Associations.
pub const ASSOCIATIONS: &[(&str, &str)] = &[
    ("c", "C Source File (*.c)"),
    ("cpp", "C++ Source File (*.cpp)"),
    ("cxx", "C++ Source File (*.cxx)"),
    ("h", "C Header File (*.h)"),
    ("hpp", "C++ Header File (*.hpp)"),
    ("hxx", "C++ Header File (*.hxx)"),
    ("dev", "Dev-C++ Project File (*.dev)"),
    ("rc", "Resource Source File (*.rc)"),
    ("template", "Dev-C++ Template File (*.template)"),
];

/// Default enabled state for each file association.
pub fn default_associations() -> Vec<(String, bool)> {
    ASSOCIATIONS
        .iter()
        .map(|(ext, _)| {
            let on = !matches!(*ext, "cxx" | "hxx");
            ((*ext).to_string(), on)
        })
        .collect()
}

/// All persistent editor/environment settings (data fields and pure helpers only).
#[derive(Clone, PartialEq, Debug)]
pub struct EditorSettings {
    // ---- Editor Options > General ----
    pub auto_indent: bool,
    pub indent_braces: bool,
    pub insert_mode: bool,
    pub search_at_cursor: bool,
    pub group_undo: bool,
    pub insert_dropped_files: bool,
    pub show_hidden_chars: bool,
    pub show_indent_guides: bool,
    pub trim_trailing: bool,
    pub home_after_indent: bool,
    pub cursor_past_eof: bool,
    pub cursor_past_eol: bool,
    pub show_scrollbars: bool,
    pub page_half: bool,
    pub show_line_hint: bool,
    pub show_mouseover_hints: bool,
    pub show_function_hints: bool,
    pub insert_caret: String,
    pub overwrite_caret: String,
    pub highlight_matching: bool,
    pub right_margin_enabled: bool,
    pub right_margin_width: u32,
    pub right_margin_color: String,
    pub use_tab_char: bool,
    pub tab_auto_indent: bool,
    pub tab_size: u32,
    pub highlight_current_line: bool,
    pub highlight_current_line_color: String,
    // ---- Editor Options > Fonts ----
    pub editor_font: String,
    pub gutter_visible: bool,
    pub gutter_auto_size: bool,
    pub gutter_custom_font: bool,
    pub gutter_line_numbers: bool,
    pub gutter_start_zero: bool,
    pub gutter_leading_zeros: bool,
    pub gutter_width: u32,
    pub gutter_font: String,
    pub gutter_font_size: f32,
    // ---- Editor Options > Colors ----
    pub colors: Vec<ElementColor>,
    pub saved_colors: Vec<ElementColor>,
    pub color_theme: String,
    /// Named color themes saved from Editor Options > Colors.
    pub saved_themes: Vec<SavedTheme>,
    pub syntax_filetypes_enabled: bool,
    pub syntax_filetypes: String,
    // ---- Editor Options > Snippets ----
    pub snippets: Vec<Snippet>,
    pub default_source: String,
    // ---- Editor Options > Completion ----
    pub symbol_completion: bool,
    pub complete_braces: bool,
    pub complete_parens: bool,
    pub complete_includes: bool,
    pub complete_brackets: bool,
    pub complete_multiline_comments: bool,
    pub complete_single_quotes: bool,
    pub complete_double_quotes: bool,
    pub delete_closing: bool,
    pub completion_min_prefix: u32,
    pub completion_fuzzy: bool,
    pub completion_show_details: bool,
    pub completion_max_items: u32,
    pub custom_completions: Vec<CustomCompletion>,
    /// All visual/customization settings persisted together in theme.json.
    pub theme_config: ThemeSettings,
    // ---- Editor Options > Autosave ----
    pub autosave_enabled: bool,
    pub autosave_interval: u32,
    pub autosave_files: usize,
    pub autosave_naming: usize,
    // ---- Environment Options > General ----
    pub default_cpp_project: bool,
    pub create_backups: bool,
    pub minimize_on_run: bool,
    pub toolbars_fullscreen: bool,
    pub multiline_tabs: bool,
    pub pause_after_run: bool,
    pub check_associations: bool,
    pub recent_limit: u32,
    pub tab_location: String,
    pub language: String,
    pub theme: String,
    pub ui_font: String,
    pub ui_font_size: u32,
    pub watch_under_mouse: bool,
    pub show_progress: bool,
    pub auto_close_progress: bool,
    pub project_auto_open: usize,
    // ---- UI context saved by SaveOptions on close ----
    pub show_left_pages: bool,
    pub left_active_page: usize,
    pub project_width: f32,
    pub output_height: f32,
    pub project_float: bool,
    pub message_float: bool,
    pub toolbar_positions: [[i32; 2]; 9],
    pub window_rect: [f32; 4],
    /// Last dragged position of each dialog window keyed by dialog id.
    pub dialog_positions: Vec<(String, [f32; 2])>,
    pub project_window_rect: [f32; 4],
    pub report_window_rect: [f32; 4],
    // ---- Environment Options > Directories ----
    pub options_dir: String,
    pub user_dir: String,
    pub templates_dir: String,
    pub icons_dir: String,
    pub lang_dir: String,
    pub splash_image: String,
    // ---- Environment Options > External Programs / File Associations ----
    pub external_programs: Vec<(String, String)>,
    pub associations: Vec<(String, bool)>,
    // ---- Pre-existing settings ----
    pub font_size: f32,
    pub parameters: String,
    pub dark_editor: bool,
    pub show_statusbar: bool,
    pub toolbar_groups: [bool; 9],
    pub recent: Vec<String>,
    pub compiler_sets: Vec<CompilerSet>,
    pub active_set: usize,
    pub custom_tools: Vec<CustomTool>,
    pub print_landscape: bool,
    pub print_paper: String,
    pub browser_program: String,
    pub environment: String,
    pub shortcuts: Vec<(String, String)>,
}

impl EditorSettings {
    /// Returns the currently selected compiler set.
    pub fn active(&self) -> &CompilerSet {
        &self.compiler_sets[self
            .active_set
            .min(self.compiler_sets.len().saturating_sub(1))]
    }

    /// Looks up a color element by name.
    pub fn element(&self, name: &str) -> Option<&ElementColor> {
        self.colors.iter().find(|c| c.name == name)
    }

    /// Returns an element foreground color or a fallback.
    pub fn element_fg(&self, name: &str, fallback: [u8; 3]) -> Rgba {
        self.element(name).map_or(opaque(fallback), |c| c.fg)
    }

    /// Returns an element background color or a fallback.
    pub fn element_bg(&self, name: &str, fallback: [u8; 3]) -> Rgba {
        self.element(name).map_or(opaque(fallback), |c| c.bg)
    }

    /// Background color of the editor, taken from the Identifier element.
    pub fn editor_bg(&self) -> Rgba {
        self.element("Identifier").map_or(
            opaque(if self.dark_editor {
                [0x2a, 0x30, 0x33]
            } else {
                [0xff, 0xff, 0xff]
            }),
            |c| c.bg,
        )
    }

    /// Applies a built-in syntax color theme while keeping chrome colors.
    pub fn apply_theme(&mut self, name: &str) {
        // Preserve customized editor chrome (gutter, selection, breakpoints...)
        // when switching themes; themes only restyle syntax elements.
        let chrome: Vec<(String, ElementColor)> = self
            .colors
            .iter()
            .filter(|c| !is_syntax_element(&c.name))
            .map(|c| (c.name.clone(), c.clone()))
            .collect();
        let merge_chrome = |mut colors: Vec<ElementColor>| {
            for c in &mut colors {
                if is_syntax_element(&c.name) {
                    continue;
                }
                if let Some((_, old)) = chrome.iter().find(|(n, _)| n == &c.name) {
                    *c = old.clone();
                }
            }
            colors
        };
        if let Some((dark, colors)) = theme_colors(name) {
            self.dark_editor = dark;
            self.colors = merge_chrome(colors);
            self.color_theme = if name == "Dark" {
                String::new()
            } else {
                name.to_string()
            };
        } else if name.is_empty() && !self.saved_colors.is_empty() {
            // Custom saved colors.
            let dark = self
                .saved_colors
                .iter()
                .find(|c| c.name == "Identifier")
                .map_or(self.dark_editor, |c| {
                    let l = c.bg[0] as u32 * 30 + c.bg[1] as u32 * 59 + c.bg[2] as u32 * 11;
                    l < 128 * 100
                });
            let mut colors = merge_chrome(self.saved_colors.clone());
            // Older saved themes only contained the 12 syntax elements.
            for def in default_colors(dark) {
                if !colors.iter().any(|c| c.name == def.name) {
                    colors.push(def);
                }
            }
            self.colors = colors;
            self.dark_editor = dark;
            self.color_theme = String::new();
        }
    }

    /// Applies a named saved color theme to the editor colors.
    pub fn apply_saved_theme(&mut self, name: &str) -> bool {
        let Some(theme) = self.saved_themes.iter().find(|t| t.name == name).cloned() else {
            return false;
        };
        let mut colors = theme.colors;
        let dark = colors
            .iter()
            .find(|c| c.name == "Identifier")
            .map_or(self.dark_editor, |c| {
                let l = c.bg[0] as u32 * 30 + c.bg[1] as u32 * 59 + c.bg[2] as u32 * 11;
                l < 128 * 100
            });
        for def in default_colors(dark) {
            if !colors.iter().any(|c| c.name == def.name) {
                colors.push(def);
            }
        }
        self.colors = colors;
        self.dark_editor = dark;
        self.color_theme = name.to_string();
        true
    }

    /// Saves the current colors under a name, replacing an existing theme with that name.
    pub fn save_named_theme(&mut self, name: &str) {
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        let theme = SavedTheme::new(name, self.colors.clone());
        if let Some(existing) = self.saved_themes.iter_mut().find(|t| t.name == name) {
            *existing = theme;
        } else {
            self.saved_themes.push(theme);
        }
        self.saved_colors = self.colors.clone();
        self.color_theme = name.to_string();
    }

    /// Returns the remembered screen position for a dialog key.
    pub fn dialog_position(&self, key: &str) -> Option<[f32; 2]> {
        self.dialog_positions
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, p)| *p)
    }

    /// Records the last screen position of a dialog key.
    pub fn set_dialog_position(&mut self, key: &str, pos: [f32; 2]) {
        if let Some(entry) = self.dialog_positions.iter_mut().find(|(k, _)| k == key) {
            entry.1 = pos;
        } else {
            self.dialog_positions.push((key.to_string(), pos));
        }
    }

    /// True if the file extension should be syntax highlighted.
    pub fn highlights_file(&self, name: &str) -> bool {
        if !self.syntax_filetypes_enabled {
            return false;
        }
        let Some(ext) = std::path::Path::new(name)
            .extension()
            .and_then(|e| e.to_str())
        else {
            return false;
        };
        let ext = ext.to_ascii_lowercase();
        self.syntax_filetypes
            .split([';', ',', ' '])
            .filter(|s| !s.is_empty())
            .any(|s| s.trim_start_matches("*.").eq_ignore_ascii_case(&ext))
    }
}

/// Backwards-compatible settings type name.
pub type Settings = EditorSettings;
