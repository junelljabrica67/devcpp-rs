//! Plain `key=value` settings: one function per settings section.

use super::*;

/// Applies a plain (non-indexed) key to the settings, remembering flat compiler keys.
pub(super) fn apply_simple_key(
    s: &mut Settings,
    k: &str,
    v: &str,
    legacy: &mut Vec<(String, String)>,
) {
    let _handled = apply_editing_key(s, k, v)
        || apply_gutter_key(s, k, v)
        || apply_color_key(s, k, v)
        || apply_completion_key(s, k, v)
        || apply_environment_key(s, k, v)
        || apply_layout_key(s, k, v)
        || apply_directory_key(s, k, v)
        || apply_general_key(s, k, v)
        || apply_indexed_key(s, k, v)
        || collect_legacy_key(k, v, legacy);
}

/// Remembers the flat compiler keys written as plain keys.
fn collect_legacy_key(k: &str, v: &str, legacy: &mut Vec<(String, String)>) -> bool {
    let is_legacy = matches!(
        k,
        "standard"
            | "compiler_flags"
            | "linker_flags"
            | "include_dirs"
            | "library_dirs"
            | "gcc_program"
            | "gxx_program"
            | "make_program"
            | "gdb_program"
            | "windres_program"
            | "gprof_program"
    );
    if is_legacy {
        legacy.push((k.into(), v.into()));
    }
    is_legacy
}

/// Applies cursor, indentation, margin and display option keys.
fn apply_editing_key(s: &mut Settings, k: &str, v: &str) -> bool {
    match k {
        "auto_indent" => s.auto_indent = truth(v, s.auto_indent),
        "indent_braces" => s.indent_braces = truth(v, s.indent_braces),
        "insert_mode" => s.insert_mode = truth(v, s.insert_mode),
        "search_at_cursor" => s.search_at_cursor = truth(v, s.search_at_cursor),
        "group_undo" => s.group_undo = truth(v, s.group_undo),
        "insert_dropped_files" => s.insert_dropped_files = truth(v, s.insert_dropped_files),
        "show_hidden_chars" => s.show_hidden_chars = truth(v, s.show_hidden_chars),
        "show_indent_guides" => s.show_indent_guides = truth(v, s.show_indent_guides),
        "highlight_active_guide" => s.highlight_active_guide = truth(v, s.highlight_active_guide),
        "classic_fold_markers" => s.classic_fold_markers = truth(v, s.classic_fold_markers),
        "trim_trailing" => s.trim_trailing = truth(v, s.trim_trailing),
        "home_after_indent" => s.home_after_indent = truth(v, s.home_after_indent),
        "cursor_past_eof" => s.cursor_past_eof = truth(v, s.cursor_past_eof),
        "cursor_past_eol" => s.cursor_past_eol = truth(v, s.cursor_past_eol),
        "show_scrollbars" => s.show_scrollbars = truth(v, s.show_scrollbars),
        "page_half" => s.page_half = truth(v, s.page_half),
        "show_line_hint" => s.show_line_hint = truth(v, s.show_line_hint),
        "show_mouseover_hints" => s.show_mouseover_hints = truth(v, s.show_mouseover_hints),
        "show_function_hints" => s.show_function_hints = truth(v, s.show_function_hints),
        "insert_caret" => s.insert_caret = v.into(),
        "overwrite_caret" => s.overwrite_caret = v.into(),
        "highlight_matching" => s.highlight_matching = truth(v, s.highlight_matching),
        "right_margin_enabled" => s.right_margin_enabled = truth(v, s.right_margin_enabled),
        "right_margin_width" => {
            s.right_margin_width = v.parse().unwrap_or(s.right_margin_width).clamp(1, 500)
        }
        "right_margin_color" => s.right_margin_color = v.into(),
        "use_tab_char" => s.use_tab_char = truth(v, s.use_tab_char),
        "tab_auto_indent" => s.tab_auto_indent = truth(v, s.tab_auto_indent),
        "tab_size" => s.tab_size = v.parse().unwrap_or(s.tab_size).clamp(1, 16),
        "highlight_current_line" => s.highlight_current_line = truth(v, s.highlight_current_line),
        "highlight_current_line_color" => s.highlight_current_line_color = v.into(),
        _ => return false,
    }
    true
}

/// Applies editor font and gutter keys.
fn apply_gutter_key(s: &mut Settings, k: &str, v: &str) -> bool {
    match k {
        "editor_font" => s.editor_font = v.into(),
        "gutter_visible" => s.gutter_visible = truth(v, s.gutter_visible),
        "gutter_auto_size" => s.gutter_auto_size = truth(v, s.gutter_auto_size),
        "gutter_custom_font" => s.gutter_custom_font = truth(v, s.gutter_custom_font),
        "gutter_line_numbers" => s.gutter_line_numbers = truth(v, s.gutter_line_numbers),
        "gutter_start_zero" => s.gutter_start_zero = truth(v, s.gutter_start_zero),
        "gutter_leading_zeros" => s.gutter_leading_zeros = truth(v, s.gutter_leading_zeros),
        "gutter_width" => s.gutter_width = v.parse().unwrap_or(s.gutter_width).clamp(1, 9),
        "gutter_font" => s.gutter_font = v.into(),
        "gutter_font_size" => {
            s.gutter_font_size = v
                .parse::<f32>()
                .unwrap_or(s.gutter_font_size)
                .clamp(6.0, 40.0)
        }
        _ => return false,
    }
    true
}

/// Applies color theme and syntax file type keys.
fn apply_color_key(s: &mut Settings, k: &str, v: &str) -> bool {
    match k {
        "color_theme" => s.color_theme = v.into(),
        "syntax_filetypes_enabled" => {
            s.syntax_filetypes_enabled = truth(v, s.syntax_filetypes_enabled)
        }
        "syntax_filetypes" => s.syntax_filetypes = v.into(),
        "default_source" => s.default_source = decode(v),
        _ => return false,
    }
    true
}

/// Applies code completion and autosave keys.
fn apply_completion_key(s: &mut Settings, k: &str, v: &str) -> bool {
    match k {
        "symbol_completion" => s.symbol_completion = truth(v, s.symbol_completion),
        "complete_braces" => s.complete_braces = truth(v, s.complete_braces),
        "complete_parens" => s.complete_parens = truth(v, s.complete_parens),
        "complete_includes" => s.complete_includes = truth(v, s.complete_includes),
        "complete_brackets" => s.complete_brackets = truth(v, s.complete_brackets),
        "complete_multiline_comments" => {
            s.complete_multiline_comments = truth(v, s.complete_multiline_comments)
        }
        "complete_single_quotes" => s.complete_single_quotes = truth(v, s.complete_single_quotes),
        "complete_double_quotes" => s.complete_double_quotes = truth(v, s.complete_double_quotes),
        "delete_closing" => s.delete_closing = truth(v, s.delete_closing),
        "completion_min_prefix" => {
            s.completion_min_prefix = v.parse().unwrap_or(s.completion_min_prefix).clamp(1, 10)
        }
        "completion_fuzzy" => s.completion_fuzzy = truth(v, s.completion_fuzzy),
        "completion_show_details" => {
            s.completion_show_details = truth(v, s.completion_show_details)
        }
        "completion_max_items" => {
            s.completion_max_items = v.parse().unwrap_or(s.completion_max_items).clamp(1, 500)
        }
        "autosave_enabled" => s.autosave_enabled = truth(v, s.autosave_enabled),
        "autosave_interval" => {
            s.autosave_interval = v.parse().unwrap_or(s.autosave_interval).clamp(1, 120)
        }
        "autosave_files" => s.autosave_files = v.parse::<usize>().unwrap_or(0).min(2),
        "autosave_naming" => s.autosave_naming = v.parse::<usize>().unwrap_or(0).min(2),
        _ => return false,
    }
    true
}

/// Applies environment option keys.
fn apply_environment_key(s: &mut Settings, k: &str, v: &str) -> bool {
    match k {
        "default_cpp_project" => s.default_cpp_project = truth(v, s.default_cpp_project),
        "create_backups" => s.create_backups = truth(v, s.create_backups),
        "minimize_on_run" => s.minimize_on_run = truth(v, s.minimize_on_run),
        "toolbars_fullscreen" => s.toolbars_fullscreen = truth(v, s.toolbars_fullscreen),
        "multiline_tabs" => s.multiline_tabs = truth(v, s.multiline_tabs),
        "pause_after_run" => s.pause_after_run = truth(v, s.pause_after_run),
        "check_associations" => s.check_associations = truth(v, s.check_associations),
        "recent_limit" => s.recent_limit = v.parse().unwrap_or(s.recent_limit).clamp(1, 50),
        "tab_location" => s.tab_location = v.into(),
        "language" => s.language = v.into(),
        "theme" => s.theme = v.into(),
        "ui_font" => s.ui_font = v.into(),
        "ui_font_size" => s.ui_font_size = v.parse().unwrap_or(s.ui_font_size).clamp(6, 24),
        "watch_under_mouse" => s.watch_under_mouse = truth(v, s.watch_under_mouse),
        "show_progress" => s.show_progress = truth(v, s.show_progress),
        "auto_close_progress" => s.auto_close_progress = truth(v, s.auto_close_progress),
        "project_auto_open" => s.project_auto_open = v.parse::<usize>().unwrap_or(2).min(3),
        _ => return false,
    }
    true
}

/// Applies panel size and window rectangle keys.
fn apply_layout_key(s: &mut Settings, k: &str, v: &str) -> bool {
    match k {
        "show_left_pages" => s.show_left_pages = truth(v, true),
        "left_active_page" => s.left_active_page = v.parse::<usize>().unwrap_or(0).min(2),
        "project_width" => s.project_width = v.parse::<f32>().unwrap_or(190.0).clamp(80.0, 800.0),
        "output_height" => s.output_height = v.parse::<f32>().unwrap_or(170.0).clamp(40.0, 1200.0),
        "project_float" => s.project_float = truth(v, false),
        "message_float" => s.message_float = truth(v, false),
        "window_rect" => {
            if let Some(r) = parse_rect(v) {
                s.window_rect = r;
            }
        }
        "project_window_rect" => {
            if let Some(r) = parse_rect(v) {
                s.project_window_rect = r;
            }
        }
        "report_window_rect" => {
            if let Some(r) = parse_rect(v) {
                s.report_window_rect = r;
            }
        }
        _ => return false,
    }
    true
}

/// Applies directory and splash image keys.
fn apply_directory_key(s: &mut Settings, k: &str, v: &str) -> bool {
    match k {
        "options_dir" => s.options_dir = decode(v),
        "user_dir" => s.user_dir = decode(v),
        "templates_dir" => s.templates_dir = decode(v),
        "icons_dir" => s.icons_dir = decode(v),
        "lang_dir" => s.lang_dir = decode(v),
        "splash_image" => s.splash_image = decode(v),
        _ => return false,
    }
    true
}

/// Applies compiler-independent general keys.
fn apply_general_key(s: &mut Settings, k: &str, v: &str) -> bool {
    match k {
        "font_size" => {
            s.font_size = v.parse::<f32>().unwrap_or(12.0).clamp(8.0, 40.0);
        }
        "parameters" => s.parameters = v.into(),
        "dark_editor" => s.dark_editor = v == "true",
        "show_statusbar" => s.show_statusbar = v != "false",
        "recent" if !v.is_empty() => s.recent.push(v.into()),
        "active_set" => s.active_set = v.parse().unwrap_or(0),
        "print_landscape" => s.print_landscape = v == "true",
        "print_paper" => s.print_paper = v.into(),
        "browser_program" => s.browser_program = v.into(),
        "environment" => s.environment = multiline(v),
        "shortcut" => {
            if let Some((name, key)) = v.split_once('\t') {
                s.shortcuts.push((name.into(), key.into()));
            }
        }
        _ => return false,
    }
    true
}

/// Applies toolbar, custom tool and compiler set keys that carry an index.
fn apply_indexed_key(s: &mut Settings, k: &str, v: &str) -> bool {
    if k.starts_with("toolbar_group") {
        apply_toolbar_group(s, k, v);
    } else if k.starts_with("toolbar_pos") {
        apply_toolbar_position(s, k, v);
    } else if k.starts_with("tool_") {
        apply_custom_tool(s, k, v);
    } else if k.starts_with("set") && k.contains('_') {
        apply_compiler_set_field(s, k, v);
    } else {
        return false;
    }
    true
}

/// Applies `toolbar_group<i>=true|false`.
fn apply_toolbar_group(s: &mut Settings, k: &str, v: &str) {
    if let Ok(i) = k.trim_start_matches("toolbar_group").parse::<usize>() {
        if let Some(slot) = s.toolbar_groups.get_mut(i) {
            *slot = v != "false";
        }
    }
}

/// Applies `toolbar_pos<i>_x|y=<number>`.
fn apply_toolbar_position(s: &mut Settings, k: &str, v: &str) {
    let Some((idx, side)) = k.trim_start_matches("toolbar_pos").split_once('_') else {
        return;
    };
    let Ok(i) = idx.parse::<usize>() else { return };
    let Some(pos) = s.toolbar_positions.get_mut(i) else {
        return;
    };
    if side == "x" {
        pos[0] = v.parse().unwrap_or(pos[0]);
    } else if side == "y" {
        pos[1] = v.parse().unwrap_or(pos[1]);
    }
}

/// Applies `tool_<i>_<field>` for the Tools menu entries.
fn apply_custom_tool(s: &mut Settings, k: &str, v: &str) {
    let Some((idx, field)) = k.trim_start_matches("tool_").split_once('_') else {
        return;
    };
    let Ok(i) = idx.parse::<usize>() else { return };
    while s.custom_tools.len() <= i {
        s.custom_tools.push(CustomTool::default());
    }
    let t = &mut s.custom_tools[i];
    match field {
        "name" => t.name = v.into(),
        "command" => t.command = v.into(),
        "arguments" => t.arguments = v.into(),
        "workdir" => t.workdir = v.into(),
        _ => {}
    }
}

/// Applies `set<i>_<field>` for compiler sets, creating missing sets.
fn apply_compiler_set_field(s: &mut Settings, k: &str, v: &str) {
    let Some((idx, field)) = k[3..].split_once('_') else {
        return;
    };
    let Ok(i) = idx.parse::<usize>() else { return };
    while s.compiler_sets.len() <= i {
        s.compiler_sets
            .push(CompilerSet::new(format!("Compiler Set {}", i + 1)));
    }
    let c = &mut s.compiler_sets[i];
    match field {
        "name" => c.name = v.into(),
        "standard" => c.standard = v.into(),
        "compiler_flags" => c.compiler_flags = v.into(),
        "linker_flags" => c.linker_flags = v.into(),
        "binary_dirs" => c.binary_dirs = multiline(v),
        "library_dirs" => c.library_dirs = multiline(v),
        "c_includes" => c.c_includes = multiline(v),
        "cpp_includes" => c.cpp_includes = multiline(v),
        "march" => c.march = v.into(),
        "mtune" => c.mtune = v.into(),
        "pointer_width" => c.pointer_width = v.into(),
        "gcc_program" => c.gcc_program = v.into(),
        "gxx_program" => c.gxx_program = v.into(),
        "make_program" => c.make_program = v.into(),
        "gdb_program" => c.gdb_program = v.into(),
        "windres_program" => c.windres_program = v.into(),
        "gprof_program" => c.gprof_program = v.into(),
        _ => {}
    }
}
