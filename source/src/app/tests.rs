//! Unit tests for app state, shortcuts, search and editing helpers.

use eframe::egui::Key;

use super::*;

#[test]
fn shortcuts_are_valid_and_mapped() {
    for (name, key) in default_shortcuts() {
        assert!(action_for_shortcut(&name).is_some(), "no action for {name}");
        let (mods, k) =
            parse_shortcut(&key).unwrap_or_else(|| panic!("bad shortcut {key} for {name}"));
        if key.starts_with("Ctrl+") {
            assert!(mods.command);
        }
        if key.starts_with("Shift+") {
            assert!(mods.shift);
        }
        let _ = k;
    }
    assert_eq!(parse_shortcut("Ctrl+F9").unwrap().1, Key::F9);
    assert!(parse_shortcut("Shift+F3").unwrap().0.shift);
}

#[test]
fn positions_and_search() {
    assert_eq!(char_index("añ\nbc", 2, 2), 4);
    assert_eq!(find_from("ñ x ñ x", "x", 3), Some(6));
    assert_eq!(find_from("ñ x", "x", 3), Some(2)); // wraps around
    assert_eq!(find_from("abc", "z", 0), None);
}

fn tab_with_history(id: u64, previous_editors: Vec<u64>) -> Tab {
    Tab {
        id,
        path: None,
        name: format!("t{id}"),
        text: String::new(),
        saved: String::new(),
        cursor: (1, 1),
        selected: 0,
        top_line: 1,
        left_char: 1,
        restore_cursor: false,
        restore_scroll: false,
        breakpoints: BTreeSet::new(),
        collapsed_folds: BTreeSet::new(),
        previous_editors,
    }
}

#[test]
fn close_selects_previous_editor_history_then_wraps() {
    // Creation lineage: t1 [], t2 [1], t3 [1,2].
    let tabs = vec![
        tab_with_history(1, vec![]),
        tab_with_history(2, vec![1]),
        tab_with_history(3, vec![1, 2]),
    ];
    assert_eq!(editor_to_activate_on_close(&tabs, 2), Some(2));
    // If the most recent history entry is already closed, use the next one.
    let tabs = vec![tab_with_history(1, vec![]), tab_with_history(3, vec![1, 2])];
    assert_eq!(editor_to_activate_on_close(&tabs, 1), Some(1));
    // All history is gone: FindNextPage(..., False, True) goes backwards and
    // wraps from the first tab to the last one.
    let tabs = vec![tab_with_history(1, vec![99]), tab_with_history(2, vec![1])];
    assert_eq!(editor_to_activate_on_close(&tabs, 0), Some(2));
    assert_eq!(editor_to_activate_on_close(&tabs, 1), Some(1));
    assert_eq!(editor_to_activate_on_close(&tabs[..1], 0), None);
}

#[test]
fn history_orders_projects_before_files_without_loss() {
    let mut recent: Vec<String> = Vec::new();
    insert_history(&mut recent, "/p1.dev", true);
    insert_history(&mut recent, "/p2.dev", true);
    insert_history(&mut recent, "/a.cpp", false);
    insert_history(&mut recent, "/b.cpp", false);
    assert_eq!(recent, ["/p2.dev", "/p1.dev", "/b.cpp", "/a.cpp"]);
    // Duplicates (case-insensitive) are ignored.
    insert_history(&mut recent, "/A.CPP", false);
    assert_eq!(recent.len(), 4);
    // Original history storage is not truncated to MRUMax.
    for i in 0..25 {
        insert_history(&mut recent, &format!("/f{i}.cpp"), false);
    }
    assert_eq!(recent.len(), 29);
}

#[test]
fn matches_adjacent_and_enclosing_brackets() {
    assert_eq!(matching_braces("int main() {}", 12), Some((11, 12)));
    assert_eq!(matching_braces("int main() {}", 11), Some((11, 12)));
    let block = "{\n    if (x) {\n        y();\n    }\n}";
    let y = block.chars().position(|c| c == 'y').unwrap();
    let inner_open = block[..y].rfind('{').unwrap();
    let inner_close = block[inner_open..].find('}').unwrap() + inner_open;
    assert_eq!(matching_braces(block, y), Some((inner_open, inner_close)));
    // Brackets in strings/comments are ignored.
    let text = "{\n    \"}\" // }\n    x;\n}";
    let x = text.chars().position(|c| c == 'x').unwrap();
    assert_eq!(
        matching_braces(text, x),
        Some((0, text.chars().count() - 1))
    );
}

#[test]
fn computes_indent_guides_for_tabs_spaces_and_blanks() {
    let lines = ["fn {", "    if {", "\t\tbody", "", "    }", "}"];
    let guides = indent_guides(&lines, 4);
    assert_eq!(guides[0], Vec::<f32>::new());
    assert_eq!(guides[1], vec![0.0]);
    assert_eq!(guides[2], vec![0.0, 4.0]);
    assert_eq!(guides[3], vec![0.0, 4.0]);
    assert_eq!(guides[4], vec![0.0]);
    assert_eq!(guides[5], Vec::<f32>::new());
}

#[test]
fn named_and_hex_colors_resolve_for_editor_chrome() {
    assert_eq!(named_color("White"), [255, 255, 255]);
    assert_eq!(named_color("grey"), [128, 128, 128]);
    assert_eq!(named_color("#123456"), [0x12, 0x34, 0x56]);
    assert_eq!(named_color("abcdef"), [0xab, 0xcd, 0xef]);
    assert_eq!(named_color("not-a-color"), [128, 128, 128]);
}
