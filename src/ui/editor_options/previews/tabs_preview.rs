//! Live preview of the editor tab bar.

use super::*;

/// Draws the live tab-bar preview.
pub(crate) fn paint_tabs_preview(ui: &mut egui::Ui, theme: &settings::ThemeSettings, width: f32) {
    let bg = egui::Color32::from_rgba_unmultiplied(
        theme.tab_bar_bg[0],
        theme.tab_bar_bg[1],
        theme.tab_bar_bg[2],
        theme.tab_bar_bg[3],
    );
    let rgb = |c: Rgba| egui::Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 86.0), egui::Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 3.0, bg);
    let font = egui::FontId::proportional(12.0);
    let tabs: [(&str, bool, bool, bool); 3] = [
        ("main.cpp", false, false, false),
        ("utils.h", true, false, true),
        ("parser.cpp", false, true, false),
    ];
    let mut x = rect.left() + 6.0;
    for (label, active, hover, modified) in tabs {
        let fg = if active {
            theme.tab_active_fg
        } else {
            theme.tab_inactive_fg
        };
        let galley = ui.fonts(|f| f.layout_no_wrap(label.to_string(), font.clone(), rgb(fg)));
        let text_w = galley.size().x;
        let close_w = if theme.tab_show_close { 18.0 } else { 0.0 };
        let modified_w = if modified { 11.0 } else { 0.0 };
        let w = 9.0 + text_w + modified_w + close_w + 7.0;
        let tab_rect =
            egui::Rect::from_min_size(egui::pos2(x, rect.top() + 18.0), egui::vec2(w, 27.0));
        let fill = if active {
            rgb(theme.tab_active_bg)
        } else if hover {
            rgb(theme.tab_hover_bg)
        } else {
            rgb(theme.tab_inactive_bg)
        };
        p.rect_filled(tab_rect, 2.0, fill);
        p.galley(
            egui::pos2(
                tab_rect.left() + 8.0,
                tab_rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            rgb(fg),
        );
        if modified {
            p.circle_filled(
                egui::pos2(tab_rect.left() + 8.0 + text_w + 5.0, tab_rect.center().y),
                3.0,
                rgb(theme.tab_modified),
            );
        }
        if theme.tab_show_close {
            let close_color = if hover {
                theme.tab_close_hover
            } else {
                theme.tab_close
            };
            p.text(
                egui::pos2(tab_rect.right() - 10.0, tab_rect.center().y),
                egui::Align2::CENTER_CENTER,
                "×",
                egui::FontId::proportional(13.0),
                rgb(close_color),
            );
        }
        if active {
            let th = theme.tab_indicator_thickness.clamp(1, 6) as f32;
            let irect = if theme.tab_indicator_pos == "Bottom" {
                egui::Rect::from_min_max(
                    egui::pos2(tab_rect.left(), tab_rect.bottom() - th),
                    egui::pos2(tab_rect.right(), tab_rect.bottom()),
                )
            } else {
                egui::Rect::from_min_max(
                    egui::pos2(tab_rect.left(), tab_rect.top()),
                    egui::pos2(tab_rect.right(), tab_rect.top() + th),
                )
            };
            p.rect_filled(irect, 0.0, rgb(theme.tab_indicator));
        }
        x += w + 2.0;
    }
    p.text(
        egui::pos2(rect.left() + 8.0, rect.bottom() - 12.0),
        egui::Align2::LEFT_CENTER,
        "inactive · active · hover",
        egui::FontId::proportional(10.0),
        rgb(theme.tab_inactive_fg).gamma_multiply(0.85),
    );
}
