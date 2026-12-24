//! Per-line decorations painted behind and over the text: current-line and
//! diagnostic backgrounds, gutter (numbers, breakpoints, fold boxes),
//! indent guides, hidden characters, right margin and diagnostic underlines.

use super::*;

/// Immutable inputs shared by every decoration pass of one frame.
pub(super) struct PaintCtx<'a> {
    pub st: &'a EditorStyle,
    pub output: &'a egui::text_edit::TextEditOutput,
    pub tab: &'a Tab,
    pub view: &'a FoldView,
    pub diagnostics: &'a [Message],
    /// Line the debugger stopped on in this file.
    pub stopped_line: Option<usize>,
    /// 1-based source line of the caret.
    pub current_line: usize,
    /// Source character index of the caret.
    pub cursor_source: usize,
    /// Matching bracket pair around the caret, in source characters.
    pub active_pair: Option<(usize, usize)>,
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
    /// Folded-block ellipsis hints and where to draw them.
    pub hints: Vec<egui::Pos2>,
    /// Line whose gutter was clicked (breakpoint toggle).
    pub toggled: Option<usize>,
    /// Opening brace whose fold box was clicked.
    pub toggled_fold: Option<usize>,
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

/// Paints the decorations of every first row of a displayed source line.
pub(super) fn paint_rows(ui: &egui::Ui, p: &PaintCtx, marks: &mut Marks) {
    let (mut display_line, mut first) = (1usize, true);
    for row in &p.output.galley.rows {
        if first {
            if let Some(source_line) = p.view.source_line(display_line) {
                let y = p.origin().y + row.rect.top();
                paint_line(
                    ui,
                    p,
                    marks,
                    display_line,
                    source_line,
                    y,
                    row.rect.height(),
                );
            }
        }
        first = row.ends_with_newline;
        if first {
            display_line += 1;
        }
    }
}

fn paint_line(
    ui: &egui::Ui,
    p: &PaintCtx,
    marks: &mut Marks,
    display_line: usize,
    source_line: usize,
    y: f32,
    height: f32,
) {
    let number = egui::Rect::from_min_size(
        egui::pos2(p.gutter.left(), y),
        egui::vec2(p.gutter.width(), height),
    );
    let diag = p.line_diagnostic(source_line);
    line_background(ui, p, marks, source_line, number, diag);
    if p.st.gutter_visible {
        paint_gutter(ui, p, marks, source_line, number, diag);
    }
    let mut response = ui.interact(
        number,
        p.id.with(("gutter", source_line)),
        egui::Sense::click(),
    );
    if p.st.show_hover_hints {
        if let Some(m) = diag {
            response = response.on_hover_text(format!("Line {}: {}", m.line, m.text));
        }
    }
    // The fold box is interacted with after the gutter row so it is on top;
    // a click on it must not also toggle a breakpoint.
    let fold_clicked = if p.st.gutter_visible {
        paint_fold_marker(ui, p, marks, source_line, number)
    } else {
        false
    };
    if response.clicked() && p.st.gutter_visible && !fold_clicked {
        marks.toggled = Some(source_line);
    }
    if p.st.show_indent_guides {
        indent_guides_for(p, marks, source_line, y, height);
    }
    if p.st.show_hidden_chars {
        hidden_chars_for(p, marks, display_line, source_line);
    }
    let has_collapsed_fold = p
        .view
        .folds
        .iter()
        .any(|f| f.open_line == source_line && p.view.collapsed.contains(&f.anchor));
    if has_collapsed_fold {
        let (line_start, line_len) = p.view.display_line_span(display_line);
        let r = p.pos_of(line_start + line_len);
        marks
            .hints
            .push(p.origin() + egui::vec2(r.left() + 2.0, r.top()));
    }
}

fn line_background(
    ui: &egui::Ui,
    p: &PaintCtx,
    marks: &mut Marks,
    source_line: usize,
    number: egui::Rect,
    diag: Option<&Message>,
) {
    let st = p.st;
    let strip = egui::Rect::from_x_y_ranges(ui.clip_rect().x_range(), number.y_range());
    let fill = |color| egui::Shape::rect_filled(strip, 0.0, color);
    if st.highlight_current && source_line == p.current_line {
        marks.back.push(fill(st.current_line_color));
    }
    if p.stopped_line == Some(source_line) {
        marks.back.push(fill(rgba(st.active_bp_fg, 110)));
    } else if let Some(m) = diag {
        marks.back.push(fill(st.diag_bg(m.severity)));
    } else if p.tab.breakpoints.contains(&source_line) {
        marks.back.push(fill(rgba(st.breakpoint_bg, 170)));
    }
}

fn paint_gutter(
    ui: &egui::Ui,
    p: &PaintCtx,
    marks: &mut Marks,
    source_line: usize,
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
    if p.tab.breakpoints.contains(&source_line) {
        ui.painter().circle_filled(
            egui::pos2(p.gutter.left() + 6.0, number.center().y),
            5.0,
            rgb(st.breakpoint_fg),
        );
    }
    if st.gutter_line_numbers {
        let color = diag.map_or(rgb(st.line_number_fg), |m| st.diag_fg(m.severity));
        let shown = if st.gutter_start_zero {
            source_line.saturating_sub(1)
        } else {
            source_line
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

/// Draws the `-`/`+` fold box for a foldable opening line and returns whether
/// it was clicked.
fn paint_fold_marker(
    ui: &egui::Ui,
    p: &PaintCtx,
    marks: &mut Marks,
    source_line: usize,
    number: egui::Rect,
) -> bool {
    let Some(fold) = p.view.fold_at_line(source_line) else {
        return false;
    };
    let collapsed = p.tab.collapsed_folds.contains(&fold.anchor);
    let cx = (p.gutter.left() + p.gutter.width() - 10.0).round();
    let cy = number.center().y.round();
    let rect = egui::Rect::from_center_size(egui::pos2(cx, cy), egui::vec2(12.0, 12.0));
    let response = ui
        .interact(
            rect.expand(2.0),
            p.id.with(("fold", fold.anchor)),
            egui::Sense::click(),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(if collapsed { "Expand" } else { "Collapse" });
    let hovered = response.hovered();
    let active = p.active_pair == Some((fold.anchor, fold.close_anchor));
    let fg = if active {
        rgb(p.st.bracket_fg)
    } else if hovered {
        rgb(p.st.line_number_fg)
    } else {
        rgba(p.st.line_number_fg, 190)
    };
    let fill = if active {
        rgb(p.st.bracket_bg)
    } else if hovered {
        rgba(p.st.line_number_fg, 30)
    } else {
        Color32::TRANSPARENT
    };
    let stroke = egui::Stroke::new(1.0_f32, fg);
    if !p.st.classic_fold_markers {
        // VS Code style chevron: down when open, right when collapsed.
        let pts = if collapsed {
            [(-2.0, -4.0), (2.0, 0.0), (-2.0, 4.0)]
        } else {
            [(-4.0, -2.0), (0.0, 2.0), (4.0, -2.0)]
        };
        marks.back.push(egui::Shape::line(
            pts.map(|(x, y)| egui::pos2(cx + x, cy + y)).to_vec(),
            egui::Stroke::new(1.2_f32, rgb(p.st.line_number_fg)),
        ));
        if response.clicked() {
            marks.toggled_fold = Some(fold.anchor);
        }
        return response.clicked();
    }
    marks.back.push(egui::Shape::rect_filled(rect, 0.0, fill));
    marks.back.push(egui::Shape::rect_stroke(rect, 0.0, stroke));
    marks.back.push(egui::Shape::line_segment(
        [
            egui::pos2(rect.left() + 3.0, cy),
            egui::pos2(rect.right() - 3.0, cy),
        ],
        stroke,
    ));
    if collapsed {
        marks.back.push(egui::Shape::line_segment(
            [
                egui::pos2(cx, rect.top() + 3.0),
                egui::pos2(cx, rect.bottom() - 3.0),
            ],
            stroke,
        ));
    }
    if response.clicked() {
        marks.toggled_fold = Some(fold.anchor);
        true
    } else {
        false
    }
}

fn indent_guides_for(p: &PaintCtx, marks: &mut Marks, source_line: usize, y: f32, height: f32) {
    let st = p.st;
    let Some(cols) = p.guide_cols.get(source_line.saturating_sub(1)) else {
        return;
    };
    let active = if st.highlight_active_guide {
        active_guide(&p.guide_cols, p.current_line.saturating_sub(1))
    } else {
        None
    };
    for &col in cols {
        let lit = active.is_some_and(|(c, first, last)| {
            c == col && (first..=last).contains(&(source_line - 1))
        });
        let stroke = egui::Stroke::new(1.0_f32, rgba(st.guide_fg, if lit { 230 } else { 80 }));
        let x = (p.origin().x + col * p.char_w).round() + 0.5;
        marks.back.push(egui::Shape::line_segment(
            [egui::pos2(x, y), egui::pos2(x, y + height)],
            stroke,
        ));
    }
}

/// The guide of the block holding the caret, as (column, first, last line).
/// On a line that opens a block, that is the block it opens.
fn active_guide(guides: &[Vec<f32>], line: usize) -> Option<(f32, usize, usize)> {
    let here = guides.get(line)?.len();
    let line = match guides.get(line + 1) {
        Some(next) if next.len() > here => line + 1,
        _ => line,
    };
    let col = *guides[line].last()?;
    let inside = |i: &usize| guides[*i].contains(&col);
    let first = (0..line).rev().take_while(inside).last().unwrap_or(line);
    let last = (line + 1..guides.len()).take_while(inside).last().unwrap_or(line);
    Some((col, first, last))
}

fn hidden_chars_for(p: &PaintCtx, marks: &mut Marks, display_line: usize, source_line: usize) {
    let text = &p.view.text;
    let Some(text_line) = text.split('\n').nth(display_line.saturating_sub(1)) else {
        return;
    };
    let (line_start, _) = p.view.display_line_span(display_line);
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
    if source_line < p.total_lines {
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
    for m in p
        .diagnostics
        .iter()
        .filter(|m| m.severity != Severity::Note && m.line > 0)
    {
        let Some(display_line) = p.view.display_line(m.line) else {
            continue;
        };
        let (line_start, line_len) = p.view.display_line_span(display_line);
        if line_len == 0 {
            continue;
        }
        let start = line_start + m.col.saturating_sub(1).min(line_len - 1);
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
    if !marks.hints.is_empty() {
        let font = highlight::editor_font(st.size);
        let color = rgba(st.line_number_fg, 220);
        for pos in marks.hints {
            ui.painter()
                .text(pos, egui::Align2::LEFT_TOP, "…", font.clone(), color);
        }
    }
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
