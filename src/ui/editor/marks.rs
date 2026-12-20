//! Per-line decorations painted behind and over the text: current-line and
//! diagnostic backgrounds, gutter (numbers, breakpoints, error strips),
//! indent guides, hidden characters, right margin and diagnostic underlines.

use super::*;

/// Immutable inputs shared by every decoration pass of one frame.
pub(super) struct PaintCtx<'a> {
    pub st: &'a EditorStyle,
    pub output: &'a egui::text_edit::TextEditOutput,
    pub tab: &'a Tab,
    pub diagnostics: &'a [Message],
    /// Line the debugger stopped on in this file.
    pub stopped_line: Option<usize>,
    pub current_line: usize,
    pub gutter: egui::Rect,
    pub char_w: f32,
    pub digit_count: usize,
    pub id: egui::Id,
    pub total_lines: usize,
    pub guide_cols: Vec<Vec<f32>>,
}

/// Shapes collected while walking the rows.
#[derive(Default)]
pub(super) struct Marks {
    /// Drawn behind the text.
    pub back: Vec<egui::Shape>,
    /// Drawn over the text.
    pub underlines: Vec<egui::Shape>,
    /// Hidden-character glyphs and where to draw them.
    pub hidden: Vec<(egui::Pos2, &'static str)>,
    /// Line whose gutter was clicked (breakpoint toggle).
    pub toggled: Option<usize>,
}

impl<'a> PaintCtx<'a> {
    fn pos_of(&self, index: usize) -> egui::Rect {
        self.output.galley.pos_from_ccursor(CCursor::new(index))
    }

    fn origin(&self) -> egui::Pos2 {
        self.output.galley_pos
    }

    /// Most severe error/warning on `line`, if any.
    fn line_diagnostic(&self, line: usize) -> Option<&Message> {
        self.diagnostics
            .iter()
            .filter(|m| m.line == line && m.severity != Severity::Note)
            .min_by_key(|m| match m.severity {
                Severity::Error => 0,
                Severity::Warning => 1,
                Severity::Note => 2,
            })
    }
}

/// Paints the decorations of every first row of a source line.
pub(super) fn paint_rows(ui: &egui::Ui, p: &PaintCtx, marks: &mut Marks) {
    let (mut line, mut first) = (1, true);
    for row in &p.output.galley.rows {
        if first {
            let y = p.origin().y + row.rect.top();
            paint_line(ui, p, marks, line, y, row.rect.height());
        }
        first = row.ends_with_newline;
        if first {
            line += 1;
        }
    }
}

fn paint_line(ui: &egui::Ui, p: &PaintCtx, marks: &mut Marks, line: usize, y: f32, height: f32) {
    let number = egui::Rect::from_min_size(
        egui::pos2(p.gutter.left(), y),
        egui::vec2(p.gutter.width(), height),
    );
    let diag = p.line_diagnostic(line);
    line_background(ui, p, marks, line, number, diag);
    if p.st.gutter_visible {
        paint_gutter(ui, p, marks, line, number, diag);
    }
    let mut response = ui.interact(number, p.id.with(("gutter", line)), egui::Sense::click());
    if p.st.show_hover_hints {
        if let Some(m) = diag {
            response = response.on_hover_text(format!("Line {}: {}", m.line, m.text));
        }
    }
    if response.clicked() && p.st.gutter_visible {
        marks.toggled = Some(line);
    }
    if p.st.show_indent_guides {
        indent_guides_for(p, marks, line, y, height);
    }
    if p.st.show_hidden_chars {
        hidden_chars_for(p, marks, line);
    }
}

fn line_background(
    ui: &egui::Ui,
    p: &PaintCtx,
    marks: &mut Marks,
    line: usize,
    number: egui::Rect,
    diag: Option<&Message>,
) {
    let st = p.st;
    let strip = egui::Rect::from_x_y_ranges(ui.clip_rect().x_range(), number.y_range());
    let fill = |color| egui::Shape::rect_filled(strip, 0.0, color);
    if st.highlight_current && line == p.current_line {
        marks.back.push(fill(st.current_line_color));
    }
    if p.stopped_line == Some(line) {
        marks.back.push(fill(rgba(st.active_bp_fg, 110)));
    } else if let Some(m) = diag {
        marks.back.push(fill(st.diag_bg(m.severity)));
    } else if p.tab.breakpoints.contains(&line) {
        marks.back.push(fill(rgba(st.breakpoint_bg, 170)));
    }
}

fn paint_gutter(
    ui: &egui::Ui,
    p: &PaintCtx,
    marks: &mut Marks,
    line: usize,
    number: egui::Rect,
    diag: Option<&Message>,
) {
    let st = p.st;
    if let Some(m) = diag {
        marks.back.push(egui::Shape::rect_filled(
            egui::Rect::from_min_size(number.left_top(), egui::vec2(3.0, number.height())),
            0.0,
            st.diag_fg(m.severity),
        ));
    }
    if p.tab.breakpoints.contains(&line) {
        ui.painter().circle_filled(
            egui::pos2(p.gutter.left() + 6.0, number.center().y),
            5.0,
            rgb(st.breakpoint_fg),
        );
    }
    if st.gutter_line_numbers {
        let color = diag.map_or(rgb(st.line_number_fg), |m| st.diag_fg(m.severity));
        let shown = if st.gutter_start_zero {
            line.saturating_sub(1)
        } else {
            line
        };
        let label = if st.gutter_leading_zeros {
            format!("{shown:0width$}", width = p.digit_count)
        } else {
            shown.to_string()
        };
        ui.painter().text(
            number.right_top() - egui::vec2(18.0, 0.0),
            egui::Align2::RIGHT_TOP,
            label,
            highlight::gutter_font(st.gutter_font_size),
            color,
        );
    }
}

fn indent_guides_for(p: &PaintCtx, marks: &mut Marks, line: usize, y: f32, height: f32) {
    let st = p.st;
    let Some(cols) = p.guide_cols.get(line.saturating_sub(1)) else {
        return;
    };
    let strength = if st.highlight_current && line == p.current_line {
        112
    } else {
        68
    };
    let stroke = egui::Stroke::new(1.0_f32, rgba(st.guide_fg, strength));
    for &col in cols {
        let x = p.origin().x + col * p.char_w - 0.5;
        marks.back.push(egui::Shape::line_segment(
            [egui::pos2(x, y + 1.0), egui::pos2(x, y + height - 1.0)],
            stroke,
        ));
    }
}

fn hidden_chars_for(p: &PaintCtx, marks: &mut Marks, line: usize) {
    let text = &p.tab.text;
    let Some(text_line) = text.split('\n').nth(line.saturating_sub(1)) else {
        return;
    };
    let line_start = char_index(text, line, 1);
    for (i, ch) in text_line.chars().enumerate() {
        if ch == ' ' || ch == '\t' {
            let r = p.pos_of(line_start + i);
            let pos = p.origin() + egui::vec2(r.left(), r.top());
            if ch == '\t' {
                marks.hidden.push((pos, "→"));
            } else {
                marks
                    .hidden
                    .push((pos + egui::vec2(p.char_w * 0.25, 0.0), "·"));
            }
        }
    }
    if line < p.total_lines {
        let r = p.pos_of(line_start + text_line.chars().count());
        marks
            .hidden
            .push((p.origin() + egui::vec2(r.left(), r.top()), "↵"));
    }
}

/// Vertical ruler at the configured right margin column.
pub(super) fn paint_right_margin(ui: &egui::Ui, p: &PaintCtx, marks: &mut Marks) {
    if !p.st.right_margin_enabled {
        return;
    }
    let x = p.origin().x + p.char_w * (p.st.right_margin_width + 0.5);
    let top = p.origin().y;
    let bottom = ui.clip_rect().bottom().max(top + 10.0);
    marks.back.push(egui::Shape::line_segment(
        [egui::pos2(x, top), egui::pos2(x, bottom)],
        egui::Stroke::new(1.0_f32, p.st.right_margin_color),
    ));
}

/// Highlights and underlines compiler diagnostics.
pub(super) fn paint_diagnostics(p: &PaintCtx, marks: &mut Marks) {
    let text = &p.tab.text;
    for m in p
        .diagnostics
        .iter()
        .filter(|m| m.severity != Severity::Note && m.line > 0)
    {
        let Some(text_line) = text.split('\n').nth(m.line - 1) else {
            continue;
        };
        let line_len = text_line.chars().count();
        if line_len == 0 {
            continue;
        }
        let line_start = char_index(text, m.line, 1);
        let start = (line_start + m.col.saturating_sub(1)).min(line_start + line_len - 1);
        let end = (start + m.span.max(1)).min(line_start + line_len);
        let (p1, p2) = (p.pos_of(start), p.pos_of(end));
        let x1 = p.origin().x + p1.left();
        let x2 = p.origin().x + p2.left();
        let top = p.origin().y + p1.top();
        let rect = egui::Rect::from_min_max(
            egui::pos2(x1, top),
            egui::pos2(x2.max(x1 + 4.0), top + p1.height()),
        );
        marks.back.push(egui::Shape::rect_filled(
            rect,
            2.0,
            p.st.diag_bg(m.severity),
        ));
        marks.underlines.push(egui::Shape::line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            egui::Stroke::new(1.5_f32, p.st.diag_fg(m.severity)),
        ));
    }
}

/// Draws the collected shapes into the slot reserved behind the text.
pub(super) fn flush(
    ui: &egui::Ui,
    st: &EditorStyle,
    back_slot: egui::layers::ShapeIdx,
    marks: Marks,
) {
    ui.painter().set(back_slot, egui::Shape::Vec(marks.back));
    ui.painter().extend(marks.underlines);
    if marks.hidden.is_empty() {
        return;
    }
    let font = highlight::editor_font((st.size * 0.82).max(6.0));
    let color = rgba(st.hidden_fg, if st.dark { 130 } else { 115 });
    for (pos, glyph) in marks.hidden {
        ui.painter()
            .text(pos, egui::Align2::LEFT_TOP, glyph, font.clone(), color);
    }
}
