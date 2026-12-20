//! Scans the settings file: plain keys are applied right away, indexed keys
//! (colors, snippets, themes...) are collected for `entries.rs`.

use super::keys::apply_simple_key;
use super::*;

/// One `<prefix><index>_<field>=value` line: index, field and value.
pub(super) type Indexed = Vec<(usize, String, String)>;

/// Indexed lines gathered while scanning the settings file.
#[derive(Default)]
pub(super) struct Entries {
    pub colors: Indexed,
    pub saved_colors: Indexed,
    pub snippets: Indexed,
    pub programs: Indexed,
    pub custom: Indexed,
    pub theme_meta: Indexed,
    pub theme_color: Vec<(usize, usize, String, String)>,
    pub dialogs: Indexed,
    pub associations: Vec<(String, String)>,
    /// Flat compiler keys (standard, flags, program paths).
    pub legacy: Vec<(String, String)>,
    pub have_colors: bool,
    pub have_snippets: bool,
}

/// Reads every `key=value` line, applying plain keys to `s` and collecting the rest.
pub(super) fn collect(text: &str, s: &mut Settings) -> Entries {
    let mut entries = Entries::default();
    for (k, v) in text.lines().filter_map(|l| l.split_once('=')) {
        if entries.take_indexed(k, v) {
            continue;
        }
        apply_simple_key(s, k, v, &mut entries.legacy);
    }
    entries
}

/// Splits `<index>_<field>` into its numeric index and field name.
fn split_index(rest: &str) -> Option<(usize, &str)> {
    let (index, field) = rest.split_once('_')?;
    Some((index.parse().ok()?, field))
}

/// Selects one of the indexed lists of [`Entries`].
type ListPicker = fn(&mut Entries) -> &mut Indexed;

impl Entries {
    /// Stores the line when it belongs to an indexed group. Returns true when consumed.
    fn take_indexed(&mut self, k: &str, v: &str) -> bool {
        if let Some(rest) = k.strip_prefix("savedtheme") {
            if let Some((i, field)) = split_index(rest) {
                self.take_saved_theme(i, field, v);
                return true;
            }
        }
        if let Some(rest) = k.strip_prefix("dialog_pos") {
            if let Some((i, field)) = split_index(rest) {
                self.dialogs.push((i, field.to_string(), v.to_string()));
                return true;
            }
        }
        if let Some(rest) = k.strip_prefix("color") {
            if let Some((i, field)) = split_index(rest) {
                self.colors.push((i, field.to_string(), v.to_string()));
                self.have_colors |= field == "name";
                return true;
            }
        }
        self.take_list_entry(k, v) || self.take_association(k, v)
    }

    /// Stores one `savedtheme<i>_...` line as theme metadata or a theme color.
    fn take_saved_theme(&mut self, i: usize, field: &str, v: &str) {
        let color_field = field
            .strip_prefix("color")
            .and_then(|r| r.split_once('_'))
            .and_then(|(ci, f)| ci.parse::<usize>().ok().map(|j| (j, f.to_string())));
        match color_field {
            Some((j, f)) => self.theme_color.push((i, j, f, v.to_string())),
            None => self.theme_meta.push((i, field.to_string(), v.to_string())),
        }
    }

    /// Stores usercolor, snippet, extprog and customcomp lines.
    fn take_list_entry(&mut self, k: &str, v: &str) -> bool {
        let groups: [(&str, ListPicker); 4] = [
            ("usercolor", |e| &mut e.saved_colors),
            ("snippet", |e| &mut e.snippets),
            ("extprog", |e| &mut e.programs),
            ("customcomp", |e| &mut e.custom),
        ];
        for (prefix, list) in groups {
            let Some(rest) = k.strip_prefix(prefix) else {
                continue;
            };
            if let Some((i, field)) = split_index(rest) {
                list(self).push((i, field.to_string(), v.to_string()));
                self.have_snippets |= prefix == "snippet" && field == "menu";
            }
            return true;
        }
        false
    }

    /// Stores `assoc_<ext>=value` lines.
    fn take_association(&mut self, k: &str, v: &str) -> bool {
        match k.strip_prefix("assoc_") {
            Some(ext) => {
                self.associations.push((ext.to_string(), v.to_string()));
                true
            }
            None => false,
        }
    }
}
