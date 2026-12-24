//! Round-trip and compatibility tests for the settings file.

use super::*;

#[test]
fn encodes_multiline_values() {
    let s = "a\\b\nc;d";
    assert_eq!(decode(&encode(s)), s);
    assert_eq!(encode("x\ny"), "x\\ny");
    assert_eq!(decode("x\\ny"), "x\ny");
}

#[test]
fn themes_and_filetypes() {
    let s = Settings::defaults();
    assert!(s.highlights_file("main.cpp"));
    assert!(s.highlights_file("MAIN.H"));
    assert!(!s.highlights_file("notes.txt"));
    assert_eq!(s.colors.len(), COLOR_ELEMENTS.len());
    let (dark, colors) = theme_colors("Solarized Light").unwrap();
    assert!(!dark);
    assert_eq!(colors.len(), COLOR_ELEMENTS.len());
}

#[test]
fn every_setting_round_trips() {
    let mut s = Settings::defaults();
    // General editor options
    s.auto_indent = false;
    s.indent_braces = false;
    s.insert_mode = false;
    s.search_at_cursor = false;
    s.group_undo = false;
    s.insert_dropped_files = true;
    s.show_hidden_chars = true;
    s.show_indent_guides = false;
    s.trim_trailing = true;
    s.home_after_indent = false;
    s.cursor_past_eof = true;
    s.cursor_past_eol = true;
    s.show_scrollbars = false;
    s.page_half = true;
    s.show_line_hint = false;
    s.show_mouseover_hints = false;
    s.show_function_hints = false;
    s.insert_caret = "Underline".into();
    s.overwrite_caret = "Half Block".into();
    s.highlight_matching = false;
    s.right_margin_enabled = true;
    s.right_margin_width = 100;
    s.right_margin_color = "Gray".into();
    s.use_tab_char = false;
    s.tab_auto_indent = true;
    s.tab_size = 8;
    s.highlight_current_line = false;
    s.highlight_current_line_color = "Blue".into();
    // Fonts/gutter
    s.editor_font = "DejaVu Sans Mono".into();
    s.gutter_visible = false;
    s.gutter_auto_size = false;
    s.gutter_custom_font = true;
    s.gutter_line_numbers = false;
    s.gutter_start_zero = true;
    s.gutter_leading_zeros = true;
    s.gutter_width = 3;
    s.gutter_font = "Fira Code".into();
    s.gutter_font_size = 15.5;
    // Colors
    s.colors[0] = ElementColor {
        name: "Assembler".into(),
        fg: [1, 2, 3, 255],
        bg: [4, 5, 6, 255],
        bold: true,
        italic: true,
        underline: true,
    };
    s.saved_colors = vec![
        ElementColor {
            name: "Identifier".into(),
            fg: [9, 8, 7, 255],
            bg: [6, 5, 4, 255],
            bold: false,
            italic: true,
            underline: true,
        },
        ElementColor {
            name: "String".into(),
            fg: [10, 20, 30, 255],
            bg: [40, 50, 60, 255],
            bold: true,
            italic: false,
            underline: false,
        },
    ];
    s.color_theme = "Twilight".into();
    s.syntax_filetypes_enabled = false;
    s.syntax_filetypes = "c;h;cpp".into();
    // Snippets/default source
    s.snippets = vec![
        Snippet::new("if", 3, "if statement", "if (cond)\n{\n\t\n}"),
        Snippet::new("main", 2, "main function", "int main()\n{\n\treturn 0;\n}"),
    ];
    s.default_source = "// starter\n\n".into();
    // Completion/autosave
    s.symbol_completion = false;
    s.complete_braces = false;
    s.complete_parens = false;
    s.complete_includes = false;
    s.complete_brackets = false;
    s.complete_multiline_comments = true;
    s.complete_single_quotes = false;
    s.complete_double_quotes = false;
    s.delete_closing = true;
    s.completion_min_prefix = 3;
    s.completion_fuzzy = false;
    s.completion_show_details = false;
    s.completion_max_items = 42;
    s.custom_completions = vec![
        CustomCompletion::new("my_func", "my_func($0);\n", "My custom helper", "function"),
        CustomCompletion::new("my_template", "", "A custom item", "keyword"),
    ];
    s.autosave_enabled = true;
    s.autosave_interval = 30;
    s.autosave_files = 2;
    s.autosave_naming = 1;
    // Environment
    s.default_cpp_project = false;
    s.create_backups = true;
    s.minimize_on_run = true;
    s.toolbars_fullscreen = true;
    s.multiline_tabs = false;
    s.pause_after_run = false;
    s.check_associations = true;
    s.recent_limit = 25;
    s.tab_location = "Bottom".into();
    s.language = "German".into();
    s.theme = "Dark".into();
    s.ui_font = "DejaVu Sans".into();
    s.ui_font_size = 11;
    s.watch_under_mouse = true;
    s.show_progress = false;
    s.auto_close_progress = true;
    s.project_auto_open = 2;
    s.show_left_pages = false;
    s.left_active_page = 1;
    s.project_width = 321.5;
    s.output_height = 222.5;
    s.project_float = true;
    s.message_float = true;
    s.toolbar_positions = [
        [1, 2],
        [3, 4],
        [5, 6],
        [7, 8],
        [9, 10],
        [11, 12],
        [13, 14],
        [15, 16],
        [17, 18],
    ];
    s.window_rect = [10.0, 20.0, 1000.0, 700.0];
    s.dialog_positions = vec![
        ("options".to_string(), [123.5, -45.0]),
        ("prompt".to_string(), [10.0, 20.0]),
    ];
    s.saved_themes = vec![
        SavedTheme::new("Solarized Custom", s.colors[..12].to_vec()),
        SavedTheme::new("Name\nWith=Chars", s.colors.clone()),
    ];
    s.project_window_rect = [30.0, 40.0, 200.0, 300.0];
    s.report_window_rect = [50.0, 60.0, 500.0, 250.0];
    s.options_dir = "/tmp/options".into();
    s.user_dir = "/tmp/user".into();
    s.templates_dir = "/tmp/templates".into();
    s.icons_dir = "/tmp/icons".into();
    s.lang_dir = "/tmp/lang".into();
    s.splash_image = "/tmp/splash.png".into();
    s.external_programs = vec![("cpp".into(), "C:\\Tools\\run\nline".into())];
    s.associations[0].1 = false;
    s.associations[1].1 = false;
    // Legacy/root options
    s.font_size = 18.0;
    s.parameters = "-v --flag".into();
    s.dark_editor = false;
    s.show_statusbar = false;
    s.toolbar_groups = [false, true, false, true, false, true, false, true, false];
    s.recent = vec!["/a/one.cpp".into(), "/b/two.dev".into()];
    let mut set = CompilerSet::new("Custom GCC");
    set.standard = "c++20".into();
    set.compiler_flags = "-O2 -Wall".into();
    set.linker_flags = "-lm".into();
    set.binary_dirs = "/bin/one\n/bin/two".into();
    set.library_dirs = "/lib/one".into();
    set.c_includes = "/inc/c".into();
    set.cpp_includes = "/inc/cpp".into();
    set.march = "native".into();
    set.mtune = "generic".into();
    set.pointer_width = "64".into();
    set.gcc_program = "gcc-13".into();
    set.gxx_program = "g++-13".into();
    set.make_program = "gmake".into();
    set.gdb_program = "gdb".into();
    set.windres_program = "windres".into();
    set.gprof_program = "gprof".into();
    s.compiler_sets = vec![set];
    s.active_set = 0;
    s.custom_tools = vec![CustomTool {
        name: "Tool".into(),
        command: "echo".into(),
        arguments: "hi".into(),
        workdir: "/tmp".into(),
    }];
    s.print_landscape = true;
    s.print_paper = "Letter".into();
    s.browser_program = "firefox".into();
    s.environment = "A=1\nB=2".into();
    s.shortcuts = vec![
        ("Save".into(), "Ctrl+S".into()),
        ("Find".into(), "Ctrl+F".into()),
    ];

    let dir = std::env::temp_dir().join(format!("devcpp-settings-test-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("settings");
    s.save_to(&path).unwrap();
    let loaded = Settings::load_from(Some(&path));
    assert_eq!(loaded, s);
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("project_window_rect=30,40,200,300"));
    assert!(text.contains("toolbar_pos8_y=18"));
    assert!(text.contains("dialog_pos0_id=options"));
    assert!(text.contains("savedtheme0_name=Solarized Custom"));
    assert!(text.contains("savedtheme1_name=Name\\nWith=Chars"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn named_saved_themes_apply_and_replace() {
    let mut s = Settings::defaults();
    let id = s
        .colors
        .iter()
        .position(|c| c.name == "Identifier")
        .unwrap();
    s.colors[id].fg = [12, 34, 56, 255];
    s.colors[id].bg = [250, 250, 250, 255];
    s.colors[0].bold = true;
    s.save_named_theme("  My Light Theme  ");
    assert_eq!(s.saved_themes.len(), 1);
    assert_eq!(s.saved_themes[0].name, "My Light Theme");
    assert_eq!(s.saved_themes[0].colors, s.colors);
    assert_eq!(s.color_theme, "My Light Theme");

    s.apply_theme("Dark");
    assert!(s.dark_editor);
    assert!(s.apply_saved_theme("My Light Theme"));
    assert!(!s.dark_editor);
    assert_eq!(s.element("Identifier").unwrap().fg, [12, 34, 56, 255]);
    assert!(s.element("Assembler").unwrap().bold);
    assert_eq!(s.color_theme, "My Light Theme");

    s.colors[id].fg = [9, 8, 7, 255];
    s.save_named_theme("My Light Theme");
    assert_eq!(s.saved_themes.len(), 1);
    assert_eq!(s.saved_themes[0].colors[id].fg, [9, 8, 7, 255]);
    assert!(!s.apply_saved_theme("Missing Theme"));
    s.save_named_theme("   ");
    assert_eq!(s.saved_themes.len(), 1);
}

#[test]
fn dialog_positions_remember_each_key() {
    let mut s = Settings::defaults();
    assert_eq!(s.dialog_position("options"), None);
    s.set_dialog_position("options", [10.0, 20.0]);
    s.set_dialog_position("prompt", [30.0, 40.0]);
    s.set_dialog_position("options", [50.5, 60.5]);
    assert_eq!(s.dialog_positions.len(), 2);
    assert_eq!(s.dialog_position("options"), Some([50.5, 60.5]));
    assert_eq!(s.dialog_position("prompt"), Some([30.0, 40.0]));
}

#[test]
fn round_trips_the_live_settings_file() {
    let Some(home) = std::env::var_os("HOME") else {
        return;
    };
    let live = std::path::PathBuf::from(home).join(".config/devcpp-rs/settings");
    if !live.is_file() {
        return;
    }
    let loaded = Settings::load_from(Some(&live));
    let dir = std::env::temp_dir().join(format!("devcpp-settings-live-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let copy = dir.join("settings");
    loaded.save_to(&copy).unwrap();
    let reloaded = Settings::load_from(Some(&copy));
    assert_eq!(loaded, reloaded);
    // Existing user values must survive the round trip, not fall back to defaults.
    assert!(!loaded.recent.is_empty() || loaded.recent_limit == 15);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn theme_switch_keeps_customized_chrome_colors() {
    let mut s = Settings::defaults();
    if let Some(c) = s.colors.iter_mut().find(|c| c.name == "Line Numbers") {
        c.fg = [1, 2, 3, 255];
    }
    if let Some(c) = s.colors.iter_mut().find(|c| c.name == "Selection") {
        c.bg = [4, 5, 6, 255];
    }
    s.apply_theme("Twilight");
    assert_eq!(s.element("Line Numbers").unwrap().fg, [1, 2, 3, 255]);
    assert_eq!(s.element("Selection").unwrap().bg, [4, 5, 6, 255]);
    // Syntax colors come from the theme.
    assert_eq!(
        s.element("Reserved Word").unwrap().fg,
        [0xcd, 0xa8, 0x69, 255]
    );
    assert_eq!(s.colors.len(), COLOR_ELEMENTS.len());

    // A saved custom theme with only 12 syntax colors
    // gains the editor chrome defaults for the missing elements.
    s.saved_colors = s
        .colors
        .iter()
        .filter(|c| is_syntax_element(&c.name))
        .cloned()
        .collect();
    s.apply_theme("");
    assert_eq!(s.colors.len(), COLOR_ELEMENTS.len());
    assert!(s.element("Line Numbers").is_some());
    assert_eq!(
        s.element("Line Numbers").unwrap().fg,
        [0x90, 0x9c, 0xa8, 255]
    );
}

#[test]
fn loads_existing_settings_file_without_new_ui_keys() {
    let dir = std::env::temp_dir().join(format!("devcpp-settings-old-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("settings");
    std::fs::write(
        &path,
        "font_size=14\ndark_editor=true\nshow_indent_guides=true\nrecent=/a.cpp\n",
    )
    .unwrap();
    let loaded = Settings::load_from(Some(&path));
    assert_eq!(loaded.font_size, 14.0);
    assert!(loaded.dark_editor);
    assert!(loaded.show_indent_guides);
    assert_eq!(loaded.recent, vec!["/a.cpp".to_string()]);
    assert!(loaded.show_left_pages);
    assert_eq!(loaded.project_auto_open, 2);
    assert_eq!(loaded.completion_min_prefix, 2);
    assert!(loaded.completion_fuzzy);
    assert!(loaded.completion_show_details);
    assert_eq!(loaded.completion_max_items, 120);
    assert!(loaded.custom_completions.is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn theme_json_round_trips_and_persists_in_config() {
    let mut s = Settings::defaults();
    let theme = &mut s.theme_config;
    theme.custom_colors[0] = [1, 2, 3, 255];
    theme.custom_colors[15] = [4, 5, 6, 255];
    theme.ac_popup_bg = [9, 8, 7, 255];
    theme.ac_popup_border = [11, 12, 13, 255];
    theme.ac_popup_text = [14, 15, 16, 255];
    theme.ac_selected_bg = [17, 18, 19, 255];
    theme.ac_selected_text = [20, 21, 22, 255];
    theme.ac_match_highlight = [23, 24, 25, 255];
    theme.ac_color_function = [26, 27, 28, 255];
    theme.ac_color_variable = [29, 30, 31, 255];
    theme.ac_color_keyword = [32, 33, 34, 255];
    theme.ac_color_type = [35, 36, 37, 255];
    theme.ac_color_macro = [38, 39, 40, 255];
    theme.ac_enabled = false;
    theme.ac_min_prefix = 4;
    theme.ac_font_family = "Fira \"Code\" \\ Mono".into();
    theme.ac_font_size = 15.5;
    theme.ac_delay_ms = 250;
    theme.ac_max_visible = 7;
    theme.ac_case_sensitive = true;
    theme.ac_accept = "Enter".into();
    theme.tab_bar_bg = [41, 42, 43, 255];
    theme.tab_active_bg = [44, 45, 46, 255];
    theme.tab_active_fg = [47, 48, 49, 255];
    theme.tab_indicator = [50, 51, 52, 255];
    theme.tab_inactive_bg = [53, 54, 55, 255];
    theme.tab_inactive_fg = [56, 57, 58, 255];
    theme.tab_hover_bg = [59, 60, 61, 255];
    theme.tab_modified = [62, 63, 64, 255];
    theme.tab_close = [65, 66, 67, 255];
    theme.tab_close_hover = [68, 69, 70, 255];
    theme.tab_indicator_pos = "Bottom".into();
    theme.tab_indicator_thickness = 5;
    theme.tab_show_close = false;
    s.compiler_sets = vec![CompilerSet::new("System GCC")];
    let expected = s.theme_config.clone();

    let dir = std::env::temp_dir().join(format!("devcpp-theme-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings");
    s.save_to(&path).unwrap();
    let theme_text = std::fs::read_to_string(dir.join("theme.json")).unwrap();
    assert!(theme_text.starts_with("{\n  \"version\": 1,"));
    assert!(theme_text.contains("\"popup_bg\": \"#090807\""));
    assert!(theme_text.contains("\"indicator_position\": \"Bottom\""));
    let parsed = ThemeSettings::from_json(&theme_text).unwrap();
    assert_eq!(parsed, expected);
    let loaded = Settings::load_from(Some(&path));
    assert_eq!(loaded, s);
    assert_eq!(loaded.theme_config, expected);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn translucent_colors_persist_and_opaque_colors_keep_six_digit_files() {
    let mut s = Settings::defaults();
    let id = s.colors.iter().position(|c| c.name == "Comment").unwrap();
    s.colors[id].fg = [10, 20, 30, 128];
    s.colors[id].bg = [40, 50, 60, 0];
    s.right_margin_color = "#0A141E40".into();
    s.theme_config.tab_active_bg = [1, 2, 3, 77];
    s.theme_config.custom_colors[3] = [9, 8, 7, 200];
    s.compiler_sets = vec![CompilerSet::new("System GCC")];

    let dir = std::env::temp_dir().join(format!("devcpp-alpha-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings");
    s.save_to(&path).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains(&format!("color{id}_fg=0a141e80\n")));
    assert!(text.contains(&format!("color{id}_bg=28323c00\n")));
    let theme_text = std::fs::read_to_string(dir.join("theme.json")).unwrap();
    assert!(theme_text.contains("\"active_bg\": \"#0102034d\""));

    let loaded = Settings::load_from(Some(&path));
    assert_eq!(loaded.element("Comment").unwrap().fg, [10, 20, 30, 128]);
    assert_eq!(loaded.element("Comment").unwrap().bg, [40, 50, 60, 0]);
    assert_eq!(loaded.right_margin_color, "#0A141E40");
    assert_eq!(loaded.theme_config.tab_active_bg, [1, 2, 3, 77]);
    assert_eq!(loaded.theme_config.custom_colors[3], [9, 8, 7, 200]);

    // Fully opaque colors are still written as plain six-digit hex, and
    // a six-digit file loads as fully opaque.
    let mut opaque_settings = Settings::defaults();
    opaque_settings.compiler_sets = vec![CompilerSet::new("System GCC")];
    opaque_settings.save_to(&path).unwrap();
    let old_text = std::fs::read_to_string(&path).unwrap();
    assert!(old_text.contains(&format!("color{id}_fg=666e7a\n")));
    let old = Settings::load_from(Some(&path));
    assert_eq!(old.element("Comment").unwrap().fg, [0x66, 0x6e, 0x7a, 255]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn theme_json_missing_or_invalid_falls_back_to_legacy_keys() {
    let dir = std::env::temp_dir().join(format!("devcpp-theme-legacy-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings");
    std::fs::write(&path, "symbol_completion=false\ncompletion_min_prefix=4\n").unwrap();
    let no_theme = Settings::load_from(Some(&path));
    assert!(!no_theme.theme_config.ac_enabled);
    assert_eq!(no_theme.theme_config.ac_min_prefix, 4);
    assert_eq!(
        no_theme.theme_config.ac_popup_bg,
        ThemeSettings::default_dark().ac_popup_bg
    );

    // A valid theme.json takes precedence over the legacy keys.
    let mut t = ThemeSettings::default_dark();
    t.ac_enabled = true;
    t.ac_min_prefix = 1;
    t.ac_font_family = "Hack".into();
    std::fs::write(dir.join("theme.json"), t.to_json()).unwrap();
    let loaded = Settings::load_from(Some(&path));
    assert!(loaded.theme_config.ac_enabled);
    assert_eq!(loaded.theme_config.ac_min_prefix, 1);
    assert_eq!(loaded.theme_config.ac_font_family, "Hack");

    // A corrupt file is ignored rather than wiping the rest of the settings.
    std::fs::write(dir.join("theme.json"), "{broken").unwrap();
    let loaded = Settings::load_from(Some(&path));
    assert!(!loaded.theme_config.ac_enabled);
    assert_eq!(loaded.theme_config.ac_min_prefix, 4);
    assert_eq!(loaded.font_size, Settings::defaults().font_size);

    assert!(ThemeSettings::from_json("{not json").is_none());
    assert!(ThemeSettings::from_json("{\"autocomplete\": 3}").is_some());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn theme_json_normalizes_and_pads_values() {
    let partial = ThemeSettings::from_json(
        r##"{"custom_colors":["#010203"],"autocomplete":{"min_prefix":99,"font_size":999,"font_family":"  ","enabled":false},"tabs":{"indicator_thickness":0,"indicator_position":"Side"}}"##,
    ).unwrap();
    assert!(!partial.ac_enabled);
    assert_eq!(partial.ac_min_prefix, 5);
    assert_eq!(partial.ac_font_size, 40.0);
    assert_eq!(partial.ac_font_family, "Consolas");
    assert_eq!(partial.ac_accept, "Tab or Enter");
    assert_eq!(partial.custom_colors.len(), 16);
    assert_eq!(partial.custom_colors[0], [1, 2, 3, 255]);
    assert_eq!(partial.tab_indicator_thickness, 1);
    assert_eq!(partial.tab_indicator_pos, "Top");
    let high = ThemeSettings::from_json(
        r#"{"tabs":{"indicator_thickness":42,"indicator_position":"Bottom"},"autocomplete":{"max_visible":99,"delay_ms":999999,"accept":"Space","font_size":1}}"#,
    ).unwrap();
    assert_eq!(high.tab_indicator_thickness, 6);
    assert_eq!(high.tab_indicator_pos, "Bottom");
    assert_eq!(high.ac_max_visible, 30);
    assert_eq!(high.ac_delay_ms, 5000);
    assert_eq!(high.ac_accept, "Tab or Enter");
    assert_eq!(high.ac_font_size, 6.0);
}

#[test]
fn hex_colors_and_theme_paths() {
    assert_eq!(parse_hex("FF00aa"), Some([255, 0, 170]));
    assert_eq!(parse_hex("000000"), Some([0, 0, 0]));
    assert_eq!(parse_hex("fff"), None);
    assert_eq!(parse_hex("zzzzzz"), None);
    let tf = theme_file().unwrap();
    assert_eq!(tf.file_name().unwrap(), "theme.json");
    assert_eq!(tf.parent(), config_dir().as_deref());
    assert!(config_dir().unwrap().ends_with("devcpp-rs"));
}

#[test]
fn fold_colors_are_defaulted_round_tripped_and_backfilled() {
    let s = Settings::defaults();
    assert_eq!(s.colors.len(), COLOR_ELEMENTS.len());
    assert!(COLOR_ELEMENTS.ends_with(&["Fold Marker", "Fold Guide"]));
    let marker = s.element("Fold Marker").expect("default Fold Marker");
    let guide = s.element("Fold Guide").expect("default Fold Guide");
    assert_eq!(marker.fg, [0x9a, 0xa8, 0xb8, 255]);
    assert_eq!(marker.bg, [0x3a, 0x42, 0x48, 255]);
    assert_eq!(guide.fg, [0x60, 0x6c, 0x78, 255]);
    let light = default_colors(false);
    assert_eq!(
        light.iter().find(|c| c.name == "Fold Marker").unwrap().fg,
        [0x60, 0x6c, 0x7a, 255]
    );
    assert_eq!(
        light.iter().find(|c| c.name == "Fold Marker").unwrap().bg,
        [0xe6, 0xeb, 0xf0, 255]
    );
    assert_eq!(
        light.iter().find(|c| c.name == "Fold Guide").unwrap().fg,
        [0xb0, 0xb8, 0xc0, 255]
    );

    // Custom fold colors and styles survive save/load.
    let mut custom = Settings::defaults();
    custom.compiler_sets = vec![CompilerSet::new("System GCC")];
    let marker_idx = custom
        .colors
        .iter()
        .position(|c| c.name == "Fold Marker")
        .unwrap();
    custom.colors[marker_idx].fg = [1, 2, 3, 200];
    custom.colors[marker_idx].bg = [4, 5, 6, 255];
    custom.colors[marker_idx].bold = true;
    custom.colors[marker_idx].underline = true;
    let guide_idx = custom
        .colors
        .iter()
        .position(|c| c.name == "Fold Guide")
        .unwrap();
    custom.colors[guide_idx].fg = [7, 8, 9, 255];
    let dir = std::env::temp_dir().join(format!("devcpp-fold-settings-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings");
    custom.save_to(&path).unwrap();
    let loaded = Settings::load_from(Some(&path));
    assert_eq!(loaded.colors.len(), COLOR_ELEMENTS.len());
    let marker = loaded.element("Fold Marker").unwrap();
    assert_eq!(marker.fg, [1, 2, 3, 200]);
    assert_eq!(marker.bg, [4, 5, 6, 255]);
    assert!(marker.bold);
    assert!(marker.underline);
    assert_eq!(loaded.element("Fold Guide").unwrap().fg, [7, 8, 9, 255]);

    // An older settings file with only the 20 original color elements gains
    // the fold elements instead of losing or reindexing the saved colors.
    let mut legacy = Settings::defaults();
    legacy.compiler_sets = vec![CompilerSet::new("System GCC")];
    legacy.colors.truncate(20);
    legacy.colors[0].fg = [10, 20, 30, 255];
    legacy.save_to(&path).unwrap();
    let loaded = Settings::load_from(Some(&path));
    assert_eq!(loaded.colors.len(), COLOR_ELEMENTS.len());
    assert_eq!(loaded.colors[0].fg, [10, 20, 30, 255]);
    assert_eq!(
        loaded.element("Fold Marker").unwrap().fg,
        [0x9a, 0xa8, 0xb8, 255]
    );
    assert_eq!(
        loaded.element("Fold Guide").unwrap().fg,
        [0x60, 0x6c, 0x78, 255]
    );

    // Built-in themes keep customized fold chrome colors.
    let mut theme = Settings::defaults();
    theme.colors[marker_idx].fg = [21, 22, 23, 255];
    theme.colors[marker_idx].bg = [24, 25, 26, 255];
    theme.colors[guide_idx].fg = [27, 28, 29, 255];
    theme.apply_theme("Twilight");
    assert_eq!(theme.element("Fold Marker").unwrap().fg, [21, 22, 23, 255]);
    assert_eq!(theme.element("Fold Marker").unwrap().bg, [24, 25, 26, 255]);
    assert_eq!(theme.element("Fold Guide").unwrap().fg, [27, 28, 29, 255]);
    assert_eq!(theme.colors.len(), COLOR_ELEMENTS.len());

    // Older saved themes without fold entries gain the matching defaults,
    // and the 12-color saved custom theme also backfills them.
    let old_colors = theme.colors[..20].to_vec();
    theme.saved_themes = vec![SavedTheme::new("Old Light", old_colors)];
    assert!(theme.apply_saved_theme("Old Light"));
    assert_eq!(theme.colors.len(), COLOR_ELEMENTS.len());
    assert!(theme.element("Fold Marker").is_some());
    assert!(theme.element("Fold Guide").is_some());
    let syntax_only: Vec<ElementColor> = theme
        .colors
        .iter()
        .filter(|c| is_syntax_element(&c.name))
        .cloned()
        .collect();
    theme.saved_colors = syntax_only;
    theme.apply_theme("");
    assert_eq!(theme.colors.len(), COLOR_ELEMENTS.len());
    assert!(theme.element("Fold Marker").is_some());
    assert!(theme.element("Fold Guide").is_some());

    let _ = std::fs::remove_dir_all(&dir);
}
