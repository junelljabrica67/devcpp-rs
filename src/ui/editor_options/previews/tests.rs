//! Tests for the preview click mapping and painted metrics.

use super::*;

fn metrics() -> PreviewMetrics {
    PreviewMetrics {
        rect: egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(350.0, 250.0)),
        text_x: 52.0,
        content_top: 6.0,
        row_h: 16.0,
        char_w: 8.0,
        font_size: 14.0,
        clicked: None,
    }
}

fn click(row: usize, col: usize, gutter: bool) -> &'static str {
    let m = metrics();
    let x = if gutter {
        8.0
    } else {
        m.text_x + col as f32 * m.char_w + 1.0
    };
    let y = m.content_top + row as f32 * m.row_h + 4.0;
    clicked_element_name(&m, egui::pos2(x, y))
}

fn click_at_x(row: usize, x: f32) -> &'static str {
    let m = metrics();
    let y = m.content_top + row as f32 * m.row_h + 4.0;
    clicked_element_name(&m, egui::pos2(x, y))
}

#[test]
fn preview_clicks_map_tokens_gutter_and_fallbacks() {
    assert_eq!(click(0, 2, false), "Preprocessor");
    assert_eq!(click(1, 5, false), "Comment");
    assert_eq!(click(2, 0, false), "Reserved Word");
    assert_eq!(click(2, 4, false), "Identifier");
    assert_eq!(click(2, 11, false), "Matching Bracket");
    assert_eq!(click(3, 17, false), "Hexadecimal");
    assert_eq!(click(3, 24, false), "Octal");
    assert_eq!(click(3, 29, false), "Number");
    assert_eq!(click(4, 19, false), "Float");
    assert_eq!(click(5, 18, false), "Character");
    assert_eq!(click(6, 23, false), "String");
    assert_eq!(click(12, 9, false), "Identifier");
    assert_eq!(click(2, 0, true), "Line Numbers");
    assert_eq!(click(7, 0, true), "Active Breakpoint");
    assert_eq!(click(8, 0, true), "Breakpoint");
    assert_eq!(click(12, 0, true), "Error Line");
    assert_eq!(click(7, 32, false), "Active Breakpoint");
    assert_eq!(click(8, 30, false), "Selection");
    assert_eq!(click(12, 30, false), "Error Line");
    assert_eq!(click(13, 30, false), "Identifier");
    // Gutter fold chevrons and guides are selectable in the preview.
    let fold_x = preview_fold_x(metrics().text_x);
    assert_eq!(click_at_x(2, fold_x), "Fold Marker");
    assert_eq!(click_at_x(7, fold_x), "Fold Marker");
    assert_eq!(click_at_x(3, fold_x), "Fold Guide");
    assert_eq!(click_at_x(8, fold_x), "Fold Guide");
    assert_eq!(click_at_x(10, fold_x), "Fold Guide");
    assert_eq!(click_at_x(14, fold_x), "Fold Guide");
    assert_eq!(click_at_x(1, fold_x), "Line Numbers");
    assert_eq!(click_at_x(9, fold_x + 2.0), "Fold Guide");
    assert_eq!(click_at_x(9, fold_x + 5.0), "Line Numbers");
}

#[test]
fn every_preview_element_exists_in_color_list() {
    for (row, line) in LIVE_SAMPLE.iter().enumerate() {
        for col in 0..line.chars().count() {
            let name = click(row, col, false);
            assert!(
                COLOR_ELEMENTS.contains(&name),
                "{name} missing at row {row} col {col}"
            );
        }
    }
    for name in [
        "Line Numbers",
        "Active Breakpoint",
        "Breakpoint",
        "Error Line",
        "Selection",
        "Matching Bracket",
        "Fold Marker",
        "Fold Guide",
        "Reserved Word",
        "Identifier",
        "Preprocessor",
        "Comment",
        "Hexadecimal",
        "Octal",
        "Number",
        "Float",
        "Character",
        "String",
    ] {
        assert!(
            COLOR_ELEMENTS.contains(&name),
            "{name} missing from COLOR_ELEMENTS"
        );
    }
}
