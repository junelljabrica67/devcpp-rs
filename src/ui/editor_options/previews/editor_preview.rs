//! Paints the sample editor used by the Editor Options live previews.
//!
//! [`PreviewPainter`] gathers everything that is the same for every row
//! (geometry, colors, which sample rows carry which highlight) and exposes one
//! small method per visual layer.

use super::*;

fn rgb(v: Rgba) -> egui::Color32 {
    egui::Color32::from_rgba_unmultiplied(v[0], v[1], v[2], v[3])
}

/// Like [`rgb`] but additionally scaled by `a` (0-255).
fn rgba(v: Rgba, a: u8) -> egui::Color32 {
    egui::Color32::from_rgba_unmultiplied(v[0], v[1], v[2], scale_alpha(a, v[3]))
}

/// Colors of the editor chrome, resolved from the settings with
/// light/dark fallbacks.
struct ChromeColors {
    line_number: Rgba,
    selection_fg: Rgba,
    selection_bg: Rgba,
    breakpoint_fg: Rgba,
    breakpoint_bg: Rgba,
    error_fg: Rgba,
    error_bg: Rgba,
    active_fg: Rgba,
    guide: Rgba,
    hidden: Rgba,
    bracket_fg: Rgba,
    bracket_bg: Rgba,
    fold_marker_fg: Rgba,
    fold_marker_bg: Rgba,
    fold_guide: Rgba,
}

impl ChromeColors {
    fn resolve(s: &settings::Settings, dark: bool) -> Self {
        let pick = |light: [u8; 3], dark_c: [u8; 3]| if dark { dark_c } else { light };
        let fg = |name: &str, fallback: [u8; 3]| s.element(name).map_or(opaque(fallback), |e| e.fg);
        let bg = |name: &str, fallback: [u8; 3]| s.element(name).map_or(opaque(fallback), |e| e.bg);
        let red = pick([0xc0, 0x20, 0x20], [0xe0, 0x40, 0x40]);
        let pink = pick([0xff, 0xe0, 0xe0], [0x4a, 0x2b, 0x2b]);
        Self {
            line_number: fg("Line Numbers", pick([0x60, 0x6c, 0x7a], [0x90, 0x9c, 0xa8])),
            selection_fg: fg("Selection", pick([0, 0, 0], [0xd0, 0xe8, 0xff])),
            selection_bg: bg("Selection", pick([0xad, 0xd6, 0xff], [0x3d, 0x5a, 0x80])),
            breakpoint_fg: fg("Breakpoint", red),
            breakpoint_bg: bg("Breakpoint", pink),
            error_fg: fg("Error Line", red),
            error_bg: bg("Error Line", pink),
            active_fg: fg("Active Breakpoint", [0x30, 0x60, 0xd0]),
            guide: fg("Indent Guide", pick([0x60, 0x6c, 0x7a], [0xa8, 0xbc, 0xd0])),
            hidden: fg("Hidden Chars", pick([0x60, 0x6c, 0x78], [0x9a, 0xa8, 0xb8])),
            bracket_fg: fg("Matching Bracket", [0xc0, 0x00, 0x00]),
            bracket_bg: bg("Matching Bracket", [0xff, 0xff, 0xff]),
            fold_marker_fg: fg("Fold Marker", pick([0x60, 0x6c, 0x7a], [0x9a, 0xa8, 0xb8])),
            fold_marker_bg: bg("Fold Marker", pick([0xe6, 0xeb, 0xf0], [0x3a, 0x42, 0x48])),
            fold_guide: fg("Fold Guide", pick([0xb0, 0xb8, 0xc0], [0x60, 0x6c, 0x78])),
        }
    }
}

/// Which sample rows carry which highlight.
struct SampleRows {
    n: usize,
    active: usize,
    breakpoint: usize,
    error: usize,
    current: usize,
    selection: usize,
    /// Column and length of the selected word on the selection row.
    selected_word: (usize, usize),
}

impl SampleRows {
    fn pick(lines: &[&str], cursor: Option<(usize, usize)>) -> Self {
        let n = lines.len();
        let selection = if n > 8 {
            8
        } else if n > 5 {
            5
        } else {
            0
        };
        let selected_word = lines
            .get(selection)
            .and_then(|line| {
                line.find("total")
                    .map(|byte| (line[..byte].chars().count(), "total".chars().count()))
            })
            .unwrap_or((4, 4));
        Self {
            n,
            active: if n > 7 { 7 } else { n / 2 },
            breakpoint: if n > 8 {
                8
            } else if n > 3 {
                3
            } else {
                0
            },
            error: if n > 12 {
                12
            } else if n > 6 {
                6
            } else {
                n.saturating_sub(1)
            },
            current: cursor.map(|(row, _)| row).unwrap_or_else(|| {
                if n > 13 {
                    13
                } else {
                    n.saturating_sub(2)
                }
            }),
            selection,
            selected_word,
        }
    }
}

/// Everything needed to paint one preview, plus one method per layer.
struct PreviewPainter<'a> {
    ui: &'a egui::Ui,
    painter: egui::Painter,
    s: &'a settings::Settings,
    rect: egui::Rect,
    force_chrome: bool,
    dark: bool,
    palette: Palette,
    colors: ChromeColors,
    rows: SampleRows,
    font: egui::FontId,
    font_size: f32,
    row_h: f32,
    char_w: f32,
    show_gutter: bool,
    digit_count: usize,
    gutter_w: f32,
    text_x: f32,
    top: f32,
    tab_size: usize,
}

impl<'a> PreviewPainter<'a> {
    fn new(
        ui: &'a egui::Ui,
        rect: egui::Rect,
        s: &'a settings::Settings,
        lines: &[&str],
        force_chrome: bool,
        cursor: Option<(usize, usize)>,
    ) -> Self {
        let bg = s.editor_bg();
        let dark = bg[0] as u32 * 30 + bg[1] as u32 * 59 + bg[2] as u32 * 11 < 128 * 100;
        let font_size = preview_font_size(s);
        let font = highlight::editor_font(font_size);
        let row_h = ui.fonts(|f| f.row_height(&font)).max(font_size + 2.0);
        let char_w = ui.fonts(|f| f.glyph_width(&font, ' ')).max(1.0);
        let show_gutter = s.gutter_visible || force_chrome;
        let digit_count = if s.gutter_auto_size {
            lines.len().max(1).to_string().len().max(3)
        } else {
            4
        };
        let gutter_w = if show_gutter {
            (font_size * 0.65 * digit_count as f32 * s.gutter_width.max(1) as f32 + 32.0)
                .max(38.0)
                .min(rect.width() * 0.32)
        } else {
            0.0
        };
        Self {
            ui,
            painter: ui.painter_at(rect),
            s,
            rect,
            force_chrome,
            dark,
            palette: Palette::from_settings(s),
            colors: ChromeColors::resolve(s, dark),
            rows: SampleRows::pick(lines, cursor),
            font,
            font_size,
            row_h,
            char_w,
            show_gutter,
            digit_count,
            gutter_w,
            text_x: rect.left() + gutter_w + 6.0,
            top: rect.top() + 6.0,
            tab_size: s.tab_size.max(1) as usize,
        }
    }

    fn row_y(&self, i: usize) -> f32 {
        self.top + i as f32 * self.row_h
    }

    fn col_x(&self, col: usize) -> f32 {
        self.text_x + col as f32 * self.char_w
    }

    fn paint_background(&self) {
        self.painter
            .rect_filled(self.rect, 0.0, rgb(self.s.editor_bg()));
    }

    fn paint_row_background(&self, i: usize, y: f32) {
        let row_rect = egui::Rect::from_min_size(
            egui::pos2(self.rect.left(), y),
            egui::vec2(self.rect.width(), self.row_h),
        );
        let (rows, c) = (&self.rows, &self.colors);
        if self.s.highlight_current_line && i == rows.current {
            let cur = named_color_rgba(&self.s.highlight_current_line_color);
            self.painter
                .rect_filled(row_rect, 0.0, rgba(cur, if self.dark { 60 } else { 32 }));
        }
        if i == rows.active {
            self.painter
                .rect_filled(row_rect, 0.0, rgba(c.active_fg, 110));
        } else if i == rows.error {
            self.painter
                .rect_filled(row_rect, 0.0, rgba(c.error_bg, 120));
        } else if i == rows.breakpoint {
            self.painter
                .rect_filled(row_rect, 0.0, rgba(c.breakpoint_bg, 170));
        }
        if i == rows.selection {
            let (col, len) = rows.selected_word;
            let word = egui::Rect::from_min_max(
                egui::pos2(self.col_x(col), y),
                egui::pos2(self.col_x(col + len), y + self.row_h),
            );
            self.painter.rect_filled(word, 0.0, rgb(c.selection_bg));
        }
    }

    fn paint_gutter(&self, i: usize, y: f32) {
        let c = &self.colors;
        if i == self.rows.error {
            let strip = egui::Rect::from_min_size(
                egui::pos2(self.rect.left(), y),
                egui::vec2(3.0, self.row_h),
            );
            self.painter.rect_filled(strip, 0.0, rgb(c.error_fg));
        }
        if i == self.rows.breakpoint {
            self.painter.circle_filled(
                egui::pos2(self.rect.left() + 8.0, y + self.row_h * 0.5),
                (self.row_h * 0.22).clamp(3.2, 5.5),
                rgb(c.breakpoint_fg),
            );
        }
        if self.force_chrome || self.s.gutter_line_numbers {
            self.paint_line_number(i, y);
        }
        if PREVIEW_FOLDS.iter().any(|(open, _)| *open == i) {
            self.paint_fold_marker(i, y);
        }
    }

    /// Draws the compact fold chevron; the inner block shows the hover tint so
    /// both foreground and background fold-marker colors are visible here.
    fn paint_fold_marker(&self, i: usize, y: f32) {
        let x = preview_fold_x(self.text_x).round();
        let cy = (y + self.row_h * 0.5).round();
        let rect = egui::Rect::from_center_size(egui::pos2(x, cy), egui::vec2(16.0, 16.0));
        if i == PREVIEW_FOLDS[1].0 {
            self.painter.rect_filled(
                rect,
                3.0,
                rgba(self.colors.fold_marker_bg, 190),
            );
        }
        let stroke = egui::Stroke::new(1.5_f32, rgb(self.colors.fold_marker_fg));
        self.painter.add(egui::Shape::line(
            vec![
                egui::pos2(x - 3.5, cy - 1.5),
                egui::pos2(x, cy + 2.0),
                egui::pos2(x + 3.5, cy - 1.5),
            ],
            stroke,
        ));
    }

    /// Draws the vertical fold guide for each sample foldable block.
    fn paint_fold_guides(&self) {
        let x = preview_fold_x(self.text_x).round();
        for &(open, close) in PREVIEW_FOLDS {
            if close >= self.rows.n {
                continue;
            }
            let start_y = self.row_y(open) + self.row_h * 0.5 + 6.0;
            let end_y = self.row_y(close) + self.row_h * 0.5;
            self.painter.line_segment(
                [egui::pos2(x, start_y), egui::pos2(x, end_y)],
                egui::Stroke::new(1.0_f32, rgb(self.colors.fold_guide)),
            );
        }
    }

    fn paint_line_number(&self, i: usize, y: f32) {
        let s = self.s;
        let shown = if s.gutter_start_zero { i } else { i + 1 };
        let label = if s.gutter_leading_zeros {
            format!("{shown:0width$}", width = self.digit_count)
        } else {
            shown.to_string()
        };
        let color = if i == self.rows.error {
            self.colors.error_fg
        } else {
            self.colors.line_number
        };
        let size = if s.gutter_custom_font {
            s.gutter_font_size
        } else {
            self.font_size
        }
        .clamp(7.0, 20.0);
        self.painter.text(
            egui::pos2(
                self.rect.left() + self.gutter_w - 18.0,
                y + self.row_h * 0.5,
            ),
            egui::Align2::RIGHT_CENTER,
            label,
            highlight::gutter_font(size),
            rgb(color),
        );
    }

    fn paint_matching_brackets(&self, i: usize, y: f32, line: &str) {
        if self.rows.n <= 9 {
            return;
        }
        for (row, ch) in [(2usize, '{'), (9usize, '}')] {
            if row != i {
                continue;
            }
            if let Some(byte) = line.find(ch) {
                let col = line[..byte].chars().count();
                let cell = egui::Rect::from_min_size(
                    egui::pos2(self.col_x(col), y + 1.0),
                    egui::vec2(self.char_w, self.row_h - 2.0),
                )
                .expand(0.5);
                self.painter
                    .rect_filled(cell, 1.0, rgba(self.colors.bracket_bg, 90));
                self.painter.rect_stroke(
                    cell,
                    1.0,
                    egui::Stroke::new(1.0_f32, rgb(self.colors.bracket_fg)),
                );
            }
        }
    }

    fn paint_indent_guides(&self, y: f32, line: &str) {
        let mut indent = 0usize;
        for ch in line.chars() {
            match ch {
                ' ' => indent += 1,
                '\t' => indent += self.tab_size,
                _ => break,
            }
        }
        let stroke = egui::Stroke::new(1.0_f32, rgba(self.colors.guide, 75));
        let mut guide_col = self.tab_size;
        while guide_col <= indent {
            let x = self.col_x(guide_col);
            self.painter.line_segment(
                [egui::pos2(x, y + 2.0), egui::pos2(x, y + self.row_h - 2.0)],
                stroke,
            );
            guide_col += self.tab_size;
        }
    }

    fn paint_text(&self, y: f32, line: &str) {
        let job = highlight::highlight_with(line, self.font.clone(), &self.palette);
        let galley = self.ui.fonts(|f| f.layout_job(job));
        let text_y = y + ((self.row_h - galley.size().y) * 0.5).max(0.0);
        self.painter.galley(
            egui::pos2(self.text_x, text_y),
            galley,
            self.palette.text.color,
        );
    }

    fn paint_hidden_chars(&self, y: f32, line: &str) {
        let font = highlight::editor_font((self.font_size * 0.78).max(6.0));
        let color = rgba(self.colors.hidden, if self.dark { 150 } else { 130 });
        let mid = y + self.row_h * 0.5;
        let put = |col: usize, glyph: &str| {
            self.painter.text(
                egui::pos2(self.col_x(col), mid),
                egui::Align2::LEFT_CENTER,
                glyph,
                font.clone(),
                color,
            );
        };
        let mut col = 0usize;
        for ch in line.chars() {
            match ch {
                ' ' => {
                    put(col, "·");
                    col += 1;
                }
                '\t' => {
                    put(col, "→");
                    col += self.tab_size - (col % self.tab_size);
                }
                _ => col += 1,
            }
        }
        put(col, "↵");
    }

    fn paint_row(&self, i: usize, line: &str) {
        let y = self.row_y(i);
        self.paint_row_background(i, y);
        if self.show_gutter {
            self.paint_gutter(i, y);
        }
        if self.s.highlight_matching || self.force_chrome {
            self.paint_matching_brackets(i, y, line);
        }
        if self.s.show_indent_guides || self.force_chrome {
            self.paint_indent_guides(y, line);
        }
        self.paint_text(y, line);
        if self.s.show_hidden_chars || self.force_chrome {
            self.paint_hidden_chars(y, line);
        }
    }

    fn paint_right_margin(&self) {
        if !self.s.right_margin_enabled {
            return;
        }
        let x = self.col_x(self.s.right_margin_width as usize) + 0.5;
        if x > self.text_x && x < self.rect.right() {
            let color = named_color_rgba(&self.s.right_margin_color);
            let bottom = self
                .rect
                .bottom()
                .min(self.top + self.rows.n as f32 * self.row_h)
                - 4.0;
            self.painter.line_segment(
                [egui::pos2(x, self.rect.top() + 4.0), egui::pos2(x, bottom)],
                egui::Stroke::new(1.0_f32, rgba(color, if self.dark { 140 } else { 90 })),
            );
        }
    }

    fn paint_cursor(&self, cursor: Option<(usize, usize)>) {
        if let Some((row, col)) = cursor.filter(|(row, _)| *row < self.rows.n) {
            let (x, y) = (self.col_x(col), self.row_y(row));
            self.painter.line_segment(
                [egui::pos2(x, y + 1.0), egui::pos2(x, y + self.row_h - 1.0)],
                egui::Stroke::new(1.5_f32, rgb(self.colors.selection_fg)),
            );
        }
    }

    fn metrics(&self) -> PreviewMetrics {
        PreviewMetrics {
            rect: self.rect,
            text_x: self.text_x,
            content_top: self.top,
            row_h: self.row_h,
            char_w: self.char_w,
            font_size: self.font_size,
            clicked: None,
        }
    }
}

/// Paints a read-only editor preview using the current settings: syntax
/// palette, editor/gutter fonts, gutter numbering, breakpoints, error and
/// active lines, selection, matching brackets, indent guides, hidden
/// characters, current-line highlight and right margin.
pub(crate) fn paint_editor_preview(
    ui: &egui::Ui,
    rect: egui::Rect,
    s: &settings::Settings,
    lines: &[&str],
    force_chrome: bool,
    cursor: Option<(usize, usize)>,
) -> PreviewMetrics {
    let p = PreviewPainter::new(ui, rect, s, lines, force_chrome, cursor);
    p.paint_background();
    for (i, line) in lines.iter().enumerate() {
        p.paint_row(i, line);
    }
    if p.show_gutter {
        p.paint_fold_guides();
    }
    p.paint_right_margin();
    p.paint_cursor(cursor);
    p.metrics()
}
