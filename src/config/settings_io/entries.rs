//! Rebuilds list-like settings (colors, themes, snippets, dialog positions...)
//! from the indexed lines collected by `parse.rs`.

use super::parse::{Entries, Indexed};
use super::*;

impl Entries {
    /// Applies every collected group to the settings, in the order they were always loaded.
    pub(super) fn apply(self, s: &mut Settings) {
        if self.have_colors {
            s.colors = build_element_colors(s.dark_editor, self.colors);
        }
        if !self.saved_colors.is_empty() {
            s.saved_colors = build_saved_colors(self.saved_colors);
        }
        if !self.theme_meta.is_empty() || !self.theme_color.is_empty() {
            s.saved_themes = build_saved_themes(&self.theme_meta, self.theme_color);
        }
        if !self.dialogs.is_empty() {
            s.dialog_positions = build_dialog_positions(self.dialogs);
        }
        if self.have_snippets {
            s.snippets = build_snippets(self.snippets);
        }
        if !self.custom.is_empty() {
            s.custom_completions = build_custom_completions(self.custom);
        }
        if !self.programs.is_empty() {
            s.external_programs = build_external_programs(self.programs);
        }
        apply_associations(s, self.associations);
        if s.compiler_sets.is_empty() {
            s.compiler_sets.push(legacy_compiler_set(self.legacy));
        }
    }
}

/// Number of list slots needed for the highest index seen.
fn slot_count(entries: &Indexed) -> usize {
    entries.iter().map(|(i, _, _)| i + 1).max().unwrap_or(0)
}

/// Sets one field (name, colors or text styles) of an element color.
fn apply_style_field(c: &mut ElementColor, field: &str, value: &str, decode_name: bool) {
    match field {
        "name" => {
            c.name = if decode_name {
                decode(value)
            } else {
                value.to_string()
            }
        }
        "fg" => {
            if let Some(h) = parse_hex_rgba(value) {
                c.fg = h;
            }
        }
        "bg" => {
            if let Some(h) = parse_hex_rgba(value) {
                c.bg = h;
            }
        }
        "bold" => c.bold = truth(value, false),
        "italic" => c.italic = truth(value, false),
        "underline" => c.underline = truth(value, false),
        _ => {}
    }
}

/// An empty placeholder color for list slot `i`, named after the canonical element.
fn blank_element(i: usize) -> ElementColor {
    ElementColor::new(
        COLOR_ELEMENTS.get(i).copied().unwrap_or("Color"),
        [0, 0, 0],
        [0, 0, 0],
    )
}

/// Rebuilds the element color list in canonical order from saved entries.
fn build_element_colors(dark: bool, entries: Indexed) -> Vec<ElementColor> {
    let mut list = default_colors(dark);
    for (i, field, value) in entries {
        if let Some(c) = list.get_mut(i) {
            apply_style_field(c, &field, &value, false);
        }
    }
    // Keep the element list in the canonical order, using saved entries by name.
    COLOR_ELEMENTS
        .iter()
        .map(|name| {
            list.iter()
                .find(|c| c.name == *name)
                .cloned()
                .unwrap_or_else(|| ElementColor::new(name, [0, 0, 0], [0x2a, 0x30, 0x33]))
        })
        .collect()
}

/// Rebuilds the user's saved custom color set.
fn build_saved_colors(entries: Indexed) -> Vec<ElementColor> {
    let mut list: Vec<ElementColor> = (0..slot_count(&entries)).map(blank_element).collect();
    for (i, field, value) in entries {
        if let Some(c) = list.get_mut(i) {
            apply_style_field(c, &field, &value, false);
        }
    }
    list
}

/// Rebuilds the named saved themes with their element colors.
fn build_saved_themes(
    meta: &Indexed,
    colors: Vec<(usize, usize, String, String)>,
) -> Vec<SavedTheme> {
    let count = slot_count(meta).max(colors.iter().map(|(i, ..)| i + 1).max().unwrap_or(0));
    let mut themes: Vec<SavedTheme> = (0..count)
        .map(|_| SavedTheme::new("", Vec::new()))
        .collect();
    for (i, field, value) in meta {
        if let Some(t) = themes.get_mut(*i) {
            if field == "name" {
                t.name = decode(value);
            }
        }
    }
    let mut color_counts = vec![0usize; count];
    for (i, j, _, _) in &colors {
        if let Some(m) = color_counts.get_mut(*i) {
            *m = (*m).max(*j + 1);
        }
    }
    for (t, n) in themes.iter_mut().zip(color_counts) {
        t.colors = (0..n).map(blank_element).collect();
    }
    for (i, j, field, value) in colors {
        if let Some(c) = themes.get_mut(i).and_then(|t| t.colors.get_mut(j)) {
            apply_style_field(c, &field, &value, true);
        }
    }
    themes
}

/// Rebuilds remembered dialog positions, skipping incomplete entries.
fn build_dialog_positions(entries: Indexed) -> Vec<(String, [f32; 2])> {
    let max = slot_count(&entries);
    let mut ids: Vec<String> = vec![String::new(); max];
    let mut positions: Vec<[f32; 2]> = vec![[0.0, 0.0]; max];
    let mut seen = vec![false; max];
    for (i, field, value) in entries {
        match field.as_str() {
            "id" => ids[i] = value,
            "x" => {
                positions[i][0] = value.parse().unwrap_or(0.0);
                seen[i] = true;
            }
            "y" => {
                positions[i][1] = value.parse().unwrap_or(0.0);
                seen[i] = true;
            }
            _ => {}
        }
    }
    ids.into_iter()
        .zip(positions)
        .zip(seen)
        .filter(|((id, _), seen)| !id.is_empty() && *seen)
        .map(|((id, pos), _)| (id, pos))
        .collect()
}

/// Rebuilds the code snippet list.
fn build_snippets(entries: Indexed) -> Vec<Snippet> {
    let mut list: Vec<Snippet> = (0..slot_count(&entries))
        .map(|_| Snippet::new("", 1, "", ""))
        .collect();
    for (i, field, value) in entries {
        if let Some(sn) = list.get_mut(i) {
            match field.as_str() {
                "menu" => sn.menu_text = value,
                "section" => sn.section = value.parse().unwrap_or(1),
                "description" => sn.description = value,
                "code" => sn.code = decode(&value),
                _ => {}
            }
        }
    }
    list
}

/// Rebuilds the user's custom completion items.
fn build_custom_completions(entries: Indexed) -> Vec<CustomCompletion> {
    let mut list: Vec<CustomCompletion> = (0..slot_count(&entries))
        .map(|_| CustomCompletion::new("", "", "", "identifier"))
        .collect();
    for (i, field, value) in entries {
        if let Some(c) = list.get_mut(i) {
            match field.as_str() {
                "label" => c.label = decode(&value),
                "insert" => c.insert = decode(&value),
                "description" => c.description = decode(&value),
                "kind" => c.kind = decode(&value),
                _ => {}
            }
        }
    }
    list
}

/// Rebuilds the external program list (extension, program).
fn build_external_programs(entries: Indexed) -> Vec<(String, String)> {
    let mut list = vec![(String::new(), String::new()); slot_count(&entries)];
    for (i, field, value) in entries {
        if let Some(pair) = list.get_mut(i) {
            match field.as_str() {
                "ext" => pair.0 = value,
                "program" => pair.1 = decode(&value),
                _ => {}
            }
        }
    }
    list
}

/// Applies saved on/off values to the known file associations.
fn apply_associations(s: &mut Settings, entries: Vec<(String, String)>) {
    for (ext, value) in entries {
        if let Some(pair) = s.associations.iter_mut().find(|(e, _)| *e == ext) {
            pair.1 = truth(&value, pair.1);
        }
    }
}

/// Builds a "System GCC" compiler set from the flat keys of older builds.
fn legacy_compiler_set(old: Vec<(String, String)>) -> CompilerSet {
    let mut c = CompilerSet::new("System GCC");
    for (k, v) in old {
        match k.as_str() {
            "standard" => c.standard = v,
            "compiler_flags" => c.compiler_flags = v,
            "linker_flags" => c.linker_flags = v,
            "include_dirs" => {
                c.c_includes = multiline(&v);
                c.cpp_includes = multiline(&v);
            }
            "library_dirs" => c.library_dirs = multiline(&v),
            "gcc_program" => c.gcc_program = v,
            "gxx_program" => c.gxx_program = v,
            "make_program" => c.make_program = v,
            "gdb_program" => c.gdb_program = v,
            "windres_program" => c.windres_program = v,
            "gprof_program" => c.gprof_program = v,
            _ => {}
        }
    }
    c
}
