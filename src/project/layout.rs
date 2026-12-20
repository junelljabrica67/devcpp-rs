//! Editor layout (`.layout`) stored beside a project.

use super::ini::*;
use super::*;

/// Per-editor context stored in the project's `.layout` file.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnitLayout {
    pub cursor_row: usize,
    pub cursor_col: usize,
    pub top_line: usize,
    pub left_char: usize,
}

impl Default for UnitLayout {
    fn default() -> Self {
        UnitLayout {
            cursor_row: 1,
            cursor_col: 1,
            top_line: 1,
            left_char: 1,
        }
    }
}

/// Contents of a project `.layout` file: the order of open project units,
/// the focused unit and each unit's cursor/scroll position.
#[derive(Clone, Debug, Default)]
pub struct ProjectLayout {
    pub order: Vec<usize>,
    pub focused: Option<usize>,
    pub units: HashMap<usize, UnitLayout>,
}

impl Project {
    /// Returns the path of the project layout file.
    pub fn layout_path(&self) -> PathBuf {
        self.path.with_extension("layout")
    }

    /// Loads the saved project layout.
    pub fn load_layout(&self) -> ProjectLayout {
        let text = std::fs::read_to_string(self.layout_path()).unwrap_or_default();
        let sections = parse_ini_text(&text);
        let mut layout = ProjectLayout::default();
        if let Some(order) = ini_get(&sections, "Editors", "Order") {
            layout.order = order
                .split(',')
                .filter_map(|part| part.trim().parse::<usize>().ok())
                .collect();
        }
        if let Some(focused) =
            ini_get(&sections, "Editors", "Focused").and_then(|v| v.trim().parse::<isize>().ok())
        {
            if focused >= 0 {
                layout.focused = Some(focused as usize);
            }
        }
        for (section, entries) in &sections {
            let Some(rest) = section.strip_prefix("Editor_") else {
                continue;
            };
            let Ok(index) = rest.parse::<usize>() else {
                continue;
            };
            let read = |key: &str, default: usize| -> usize {
                entries
                    .iter()
                    .find(|kv| kv.0.eq_ignore_ascii_case(key))
                    .and_then(|kv| kv.1.trim().parse::<usize>().ok())
                    .unwrap_or(default)
                    .max(1)
            };
            layout.units.insert(
                index,
                UnitLayout {
                    cursor_row: read("CursorRow", 1),
                    cursor_col: read("CursorCol", 1),
                    top_line: read("TopLine", 1),
                    left_char: read("LeftChar", 1),
                },
            );
        }
        layout
    }

    /// Writes the layout while keeping any unrelated keys/sections in the file.
    pub fn save_layout(
        &self,
        order: &[usize],
        focused: Option<usize>,
        units: &HashMap<usize, UnitLayout>,
    ) -> Result<(), String> {
        let path = self.layout_path();
        let existing = std::fs::read_to_string(&path).unwrap_or_default();
        let mut sections = parse_ini_text(&existing);
        let order_text = order
            .iter()
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join(",");
        ini_set(&mut sections, "Editors", "Order", &order_text);
        match focused {
            Some(i) => ini_set(&mut sections, "Editors", "Focused", &i.to_string()),
            None => ini_set(&mut sections, "Editors", "Focused", "-1"),
        }
        for (index, pos) in units {
            let section = format!("Editor_{index}");
            ini_set(
                &mut sections,
                &section,
                "CursorRow",
                &pos.cursor_row.max(1).to_string(),
            );
            ini_set(
                &mut sections,
                &section,
                "CursorCol",
                &pos.cursor_col.max(1).to_string(),
            );
            ini_set(
                &mut sections,
                &section,
                "TopLine",
                &pos.top_line.max(1).to_string(),
            );
            ini_set(
                &mut sections,
                &section,
                "LeftChar",
                &pos.left_char.max(1).to_string(),
            );
        }
        write_ini(&path, &sections)
    }

    /// Updates only one unit's cursor/scroll context in the layout file.
    pub fn save_unit_layout(&self, index: usize, pos: UnitLayout) -> Result<(), String> {
        let path = self.layout_path();
        let existing = std::fs::read_to_string(&path).unwrap_or_default();
        let mut sections = parse_ini_text(&existing);
        let section = format!("Editor_{index}");
        ini_set(
            &mut sections,
            &section,
            "CursorRow",
            &pos.cursor_row.max(1).to_string(),
        );
        ini_set(
            &mut sections,
            &section,
            "CursorCol",
            &pos.cursor_col.max(1).to_string(),
        );
        ini_set(
            &mut sections,
            &section,
            "TopLine",
            &pos.top_line.max(1).to_string(),
        );
        ini_set(
            &mut sections,
            &section,
            "LeftChar",
            &pos.left_char.max(1).to_string(),
        );
        write_ini(&path, &sections)
    }
}
