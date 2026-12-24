//! Serializes `EditorSettings` into the `key=value` settings file, one
//! method per settings section.

use super::*;

impl EditorSettings {
    /// Builds the leading keys: basics, toolbars, recent files, shortcuts,
    /// custom tools and compiler sets.
    pub(super) fn basics_text(&self) -> String {
        let mut text = format!(
            "font_size={}\nparameters={}\ndark_editor={}\nshow_statusbar={}\nactive_set={}\nprint_landscape={}\nprint_paper={}\nbrowser_program={}\nenvironment={}\n",
            self.font_size, self.parameters, self.dark_editor, self.show_statusbar, self.active_set,
            self.print_landscape, self.print_paper, self.browser_program, oneline(&self.environment));
        for (i, visible) in self.toolbar_groups.iter().enumerate() {
            text.push_str(&format!("toolbar_group{i}={visible}\n"));
        }
        for path in &self.recent {
            text.push_str(&format!("recent={path}\n"));
        }
        for (name, key) in &self.shortcuts {
            text.push_str(&format!("shortcut={name}\t{key}\n"));
        }
        for (i, t) in self.custom_tools.iter().enumerate() {
            text.push_str(&format!("tool_{i}_name={}\ntool_{i}_command={}\ntool_{i}_arguments={}\ntool_{i}_workdir={}\n",
                t.name, t.command, t.arguments, t.workdir));
        }
        for (i, c) in self.compiler_sets.iter().enumerate() {
            text.push_str(&format!(
                "set{i}_name={}\nset{i}_standard={}\nset{i}_compiler_flags={}\nset{i}_linker_flags={}\nset{i}_binary_dirs={}\nset{i}_library_dirs={}\nset{i}_c_includes={}\nset{i}_cpp_includes={}\nset{i}_march={}\nset{i}_mtune={}\nset{i}_pointer_width={}\nset{i}_gcc_program={}\nset{i}_gxx_program={}\nset{i}_make_program={}\nset{i}_gdb_program={}\nset{i}_windres_program={}\nset{i}_gprof_program={}\n",
                c.name, c.standard, c.compiler_flags, c.linker_flags, oneline(&c.binary_dirs),
                oneline(&c.library_dirs), oneline(&c.c_includes), oneline(&c.cpp_includes),
                c.march, c.mtune, c.pointer_width, c.gcc_program, c.gxx_program, c.make_program,
                c.gdb_program, c.windres_program, c.gprof_program));
        }
        text
    }

    /// Writes the Editor Options > General keys.
    pub(super) fn write_editing(&self, text: &mut String) {
        bool_line(text, "auto_indent", self.auto_indent);
        bool_line(text, "indent_braces", self.indent_braces);
        bool_line(text, "insert_mode", self.insert_mode);
        bool_line(text, "search_at_cursor", self.search_at_cursor);
        bool_line(text, "group_undo", self.group_undo);
        bool_line(text, "insert_dropped_files", self.insert_dropped_files);
        bool_line(text, "show_hidden_chars", self.show_hidden_chars);
        bool_line(text, "show_indent_guides", self.show_indent_guides);
        bool_line(text, "highlight_active_guide", self.highlight_active_guide);
        bool_line(text, "classic_fold_markers", self.classic_fold_markers);
        bool_line(text, "trim_trailing", self.trim_trailing);
        bool_line(text, "home_after_indent", self.home_after_indent);
        bool_line(text, "cursor_past_eof", self.cursor_past_eof);
        bool_line(text, "cursor_past_eol", self.cursor_past_eol);
        bool_line(text, "show_scrollbars", self.show_scrollbars);
        bool_line(text, "page_half", self.page_half);
        bool_line(text, "show_line_hint", self.show_line_hint);
        bool_line(text, "show_mouseover_hints", self.show_mouseover_hints);
        bool_line(text, "show_function_hints", self.show_function_hints);
        text.push_str(&format!(
            "insert_caret={}\noverwrite_caret={}\n",
            self.insert_caret, self.overwrite_caret
        ));
        bool_line(text, "highlight_matching", self.highlight_matching);
        bool_line(text, "right_margin_enabled", self.right_margin_enabled);
        text.push_str(&format!(
            "right_margin_width={}\nright_margin_color={}\n",
            self.right_margin_width, self.right_margin_color
        ));
        bool_line(text, "use_tab_char", self.use_tab_char);
        bool_line(text, "tab_auto_indent", self.tab_auto_indent);
        text.push_str(&format!("tab_size={}\n", self.tab_size));
        bool_line(text, "highlight_current_line", self.highlight_current_line);
        text.push_str(&format!(
            "highlight_current_line_color={}\n",
            self.highlight_current_line_color
        ));
    }

    /// Writes the Editor Options > Fonts and gutter keys.
    pub(super) fn write_fonts(&self, text: &mut String) {
        text.push_str(&format!("editor_font={}\n", self.editor_font));
        bool_line(text, "gutter_visible", self.gutter_visible);
        bool_line(text, "gutter_auto_size", self.gutter_auto_size);
        bool_line(text, "gutter_custom_font", self.gutter_custom_font);
        bool_line(text, "gutter_line_numbers", self.gutter_line_numbers);
        bool_line(text, "gutter_start_zero", self.gutter_start_zero);
        bool_line(text, "gutter_leading_zeros", self.gutter_leading_zeros);
        text.push_str(&format!(
            "gutter_width={}\ngutter_font={}\ngutter_font_size={}\n",
            self.gutter_width, self.gutter_font, self.gutter_font_size
        ));
    }

    /// Writes the element colors, saved colors and saved themes.
    pub(super) fn write_colors(&self, text: &mut String) {
        for (i, c) in self.colors.iter().enumerate() {
            text.push_str(&format!("color{i}_name={}\ncolor{i}_fg={}\ncolor{i}_bg={}\ncolor{i}_bold={}\ncolor{i}_italic={}\ncolor{i}_underline={}\n",
                c.name, hex(c.fg), hex(c.bg), c.bold, c.italic, c.underline));
        }
        for (i, c) in self.saved_colors.iter().enumerate() {
            text.push_str(&format!("usercolor{i}_name={}\nusercolor{i}_fg={}\nusercolor{i}_bg={}\nusercolor{i}_bold={}\nusercolor{i}_italic={}\nusercolor{i}_underline={}\n",
                c.name, hex(c.fg), hex(c.bg), c.bold, c.italic, c.underline));
        }
        text.push_str(&format!(
            "color_theme={}\nsyntax_filetypes_enabled={}\nsyntax_filetypes={}\n",
            self.color_theme, self.syntax_filetypes_enabled, self.syntax_filetypes
        ));
        for (i, theme) in self.saved_themes.iter().enumerate() {
            text.push_str(&format!(
                "savedtheme{i}_name={}\nsavedtheme{i}_count={}\n",
                encode(&theme.name),
                theme.colors.len()
            ));
            for (j, c) in theme.colors.iter().enumerate() {
                text.push_str(&format!(
                    "savedtheme{i}_color{j}_name={}\nsavedtheme{i}_color{j}_fg={}\nsavedtheme{i}_color{j}_bg={}\nsavedtheme{i}_color{j}_bold={}\nsavedtheme{i}_color{j}_italic={}\nsavedtheme{i}_color{j}_underline={}\n",
                    encode(&c.name), hex(c.fg), hex(c.bg), c.bold, c.italic, c.underline));
            }
        }
    }

    /// Writes the code snippets and the default source template.
    pub(super) fn write_snippets(&self, text: &mut String) {
        for (i, sn) in self.snippets.iter().enumerate() {
            text.push_str(&format!("snippet{i}_menu={}\nsnippet{i}_section={}\nsnippet{i}_description={}\nsnippet{i}_code={}\n",
                sn.menu_text, sn.section, sn.description, encode(&sn.code)));
        }
        text.push_str(&format!(
            "default_source={}\n",
            encode(&self.default_source)
        ));
    }

    /// Writes the completion options and custom completion items.
    pub(super) fn write_completion(&self, text: &mut String) {
        bool_line(text, "symbol_completion", self.symbol_completion);
        bool_line(text, "complete_braces", self.complete_braces);
        bool_line(text, "complete_parens", self.complete_parens);
        bool_line(text, "complete_includes", self.complete_includes);
        bool_line(text, "complete_brackets", self.complete_brackets);
        bool_line(
            text,
            "complete_multiline_comments",
            self.complete_multiline_comments,
        );
        bool_line(text, "complete_single_quotes", self.complete_single_quotes);
        bool_line(text, "complete_double_quotes", self.complete_double_quotes);
        bool_line(text, "delete_closing", self.delete_closing);
        text.push_str(&format!("completion_min_prefix={}\ncompletion_fuzzy={}\ncompletion_show_details={}\ncompletion_max_items={}\n",
            self.completion_min_prefix, self.completion_fuzzy, self.completion_show_details, self.completion_max_items));
        for (i, c) in self.custom_completions.iter().enumerate() {
            text.push_str(&format!(
                "customcomp{i}_label={}\ncustomcomp{i}_insert={}\ncustomcomp{i}_description={}\ncustomcomp{i}_kind={}\n",
                encode(&c.label), encode(&c.insert), encode(&c.description), encode(&c.kind)));
        }
    }

    /// Writes the autosave options.
    pub(super) fn write_autosave(&self, text: &mut String) {
        bool_line(text, "autosave_enabled", self.autosave_enabled);
        text.push_str(&format!(
            "autosave_interval={}\nautosave_files={}\nautosave_naming={}\n",
            self.autosave_interval, self.autosave_files, self.autosave_naming
        ));
    }

    /// Writes the Environment Options > General keys.
    pub(super) fn write_environment(&self, text: &mut String) {
        bool_line(text, "default_cpp_project", self.default_cpp_project);
        bool_line(text, "create_backups", self.create_backups);
        bool_line(text, "minimize_on_run", self.minimize_on_run);
        bool_line(text, "toolbars_fullscreen", self.toolbars_fullscreen);
        bool_line(text, "multiline_tabs", self.multiline_tabs);
        bool_line(text, "pause_after_run", self.pause_after_run);
        bool_line(text, "check_associations", self.check_associations);
        text.push_str(&format!("recent_limit={}\ntab_location={}\nlanguage={}\ntheme={}\nui_font={}\nui_font_size={}\n",
            self.recent_limit, self.tab_location, self.language, self.theme, self.ui_font, self.ui_font_size));
        bool_line(text, "watch_under_mouse", self.watch_under_mouse);
        bool_line(text, "show_progress", self.show_progress);
        bool_line(text, "auto_close_progress", self.auto_close_progress);
        text.push_str(&format!("project_auto_open={}\n", self.project_auto_open));
    }

    /// Writes panel sizes, window rectangles and dialog positions.
    pub(super) fn write_layout(&self, text: &mut String) {
        bool_line(text, "show_left_pages", self.show_left_pages);
        text.push_str(&format!(
            "left_active_page={}\nproject_width={}\noutput_height={}\n",
            self.left_active_page, self.project_width, self.output_height
        ));
        bool_line(text, "project_float", self.project_float);
        bool_line(text, "message_float", self.message_float);
        text.push_str(&format!(
            "window_rect={}\nproject_window_rect={}\nreport_window_rect={}\n",
            format_rect(self.window_rect),
            format_rect(self.project_window_rect),
            format_rect(self.report_window_rect)
        ));
        for (i, (key, pos)) in self.dialog_positions.iter().enumerate() {
            text.push_str(&format!(
                "dialog_pos{i}_id={}\ndialog_pos{i}_x={}\ndialog_pos{i}_y={}\n",
                encode(key),
                pos[0],
                pos[1]
            ));
        }
        for (i, pos) in self.toolbar_positions.iter().enumerate() {
            text.push_str(&format!(
                "toolbar_pos{i}_x={}\ntoolbar_pos{i}_y={}\n",
                pos[0], pos[1]
            ));
        }
    }

    /// Writes the Environment Options > Directories keys.
    pub(super) fn write_directories(&self, text: &mut String) {
        text.push_str(&format!("options_dir={}\nuser_dir={}\ntemplates_dir={}\nicons_dir={}\nlang_dir={}\nsplash_image={}\n",
            encode(&self.options_dir), encode(&self.user_dir), encode(&self.templates_dir),
            encode(&self.icons_dir), encode(&self.lang_dir), encode(&self.splash_image)));
    }

    /// Writes external programs and file associations.
    pub(super) fn write_programs(&self, text: &mut String) {
        for (i, (ext, program)) in self.external_programs.iter().enumerate() {
            text.push_str(&format!(
                "extprog{i}_ext={ext}\nextprog{i}_program={}\n",
                encode(program)
            ));
        }
        for (ext, on) in &self.associations {
            text.push_str(&format!("assoc_{ext}={on}\n"));
        }
    }
}
