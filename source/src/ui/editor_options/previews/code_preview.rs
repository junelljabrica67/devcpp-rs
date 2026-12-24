//! Editable code box with syntax colors (snippets and default source).

use super::*;

/// Draws an editable code preview with syntax colors.
pub(crate) fn code_preview(
    ui: &mut egui::Ui,
    s: &settings::Settings,
    code: &mut String,
    rows: usize,
    id_salt: &str,
) {
    let bg = s.editor_bg();
    let fill = egui::Color32::from_rgb(bg[0], bg[1], bg[2]);
    let dark = bg[0] as u32 * 30 + bg[1] as u32 * 59 + bg[2] as u32 * 11 < 128 * 100;
    let palette = Palette::from_settings(s);
    let size = s.font_size.clamp(9.0, 18.0);
    let font = highlight::editor_font(size);
    let row_h = ui.fonts(|f| f.row_height(&font)).max(size + 2.0);
    let line_fg = s.element_fg(
        "Line Numbers",
        if dark {
            [0x90, 0x9c, 0xa8]
        } else {
            [0x60, 0x6c, 0x7a]
        },
    );
    let line_color = egui::Color32::from_rgb(line_fg[0], line_fg[1], line_fg[2]);
    let text_color = palette.text.color;
    egui::Frame::none()
        .fill(fill)
        .inner_margin(6.0)
        .show(ui, |ui| {
            ui.set_min_height(rows as f32 * (size + 4.0));
            ui.horizontal_top(|ui| {
                ui.add_space(2.0);
                let line_count = code.split('\n').count();
                if s.gutter_visible && s.gutter_line_numbers {
                    let gsize = if s.gutter_custom_font {
                        s.gutter_font_size
                    } else {
                        size
                    }
                    .clamp(8.0, 18.0);
                    let gfont = highlight::gutter_font(gsize);
                    let digit_count = if s.gutter_auto_size {
                        line_count.max(1).to_string().len().max(3)
                    } else {
                        4
                    };
                    let col_w = digit_count as f32 * gsize * 0.68 + 10.0;
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        for row in 0..line_count.max(1) {
                            let shown = if s.gutter_start_zero { row } else { row + 1 };
                            let label = if s.gutter_leading_zeros {
                                format!("{shown:0width$}", width = digit_count)
                            } else {
                                shown.to_string()
                            };
                            ui.add_sized(
                                [col_w, row_h],
                                egui::Label::new(
                                    egui::RichText::new(label)
                                        .font(gfont.clone())
                                        .color(line_color),
                                ),
                            );
                        }
                    });
                    ui.add_space(3.0);
                }
                egui::ScrollArea::both()
                    .id_salt(id_salt)
                    .max_height(rows as f32 * (size + 8.0))
                    .show(ui, |ui| {
                        let mut layouter = |ui: &egui::Ui, text: &str, _wrap: f32| {
                            let job = highlight::highlight_with(text, font.clone(), &palette);
                            ui.fonts(|f| f.layout_job(job))
                        };
                        ui.add(
                            egui::TextEdit::multiline(code)
                                .code_editor()
                                .frame(false)
                                .desired_width(f32::INFINITY)
                                .desired_rows(rows)
                                .text_color(text_color)
                                .layouter(&mut layouter),
                        );
                    });
            });
        });
}
