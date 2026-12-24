//! Matching-bracket highlighting, including the classic Dev-C++ block
//! marker (a boxed minus connected to the closing brace) in the gutter.

use super::*;

fn stroke(color: Color32) -> egui::Stroke {
    egui::Stroke::new(1.0_f32, color)
}

/// Adds the bracket decorations for the pair around the caret, if any.
pub(super) fn paint_matching(p: &PaintCtx, marks: &mut Marks) {
    if !p.st.highlight_matching {
        return;
    }
    let Some((a, b)) = matching_braces(&p.tab.text, p.cursor_source) else {
        return;
    };
    let (Some(da), Some(db)) = (p.view.display_char(a), p.view.display_char(b)) else {
        return;
    };
    let (pa, pb) = (
        p.output.galley.pos_from_ccursor(CCursor::new(da)),
        p.output.galley.pos_from_ccursor(CCursor::new(db)),
    );
    let multiline = (pa.top() - pb.top()).abs() > 1.0;
    let is_fold = p
        .view
        .folds
        .iter()
        .any(|f| f.anchor == a && f.close_anchor == b);
    if multiline && p.st.gutter_visible && p.st.classic_fold_markers {
        if is_fold {
            // The fold box itself is drawn by the gutter pass; only add the
            // connecting line down to the closing brace here.
            fold_connector(p, pa, pb, marks);
        } else {
            gutter_marker(p, pa, pb, marks);
        }
    } else {
        if multiline && p.st.classic_fold_markers {
            text_connector(p, pa, pb, marks);
        }
        for idx in [da, db] {
            brace_box(p, idx, marks);
        }
    }
}

/// Line connecting a fold box to its closing brace (the box is drawn by the
/// gutter pass).
fn fold_connector(p: &PaintCtx, pa: egui::Rect, pb: egui::Rect, marks: &mut Marks) {
    let red = stroke(rgb(p.st.bracket_fg));
    let origin = p.output.galley_pos;
    let cx = (p.gutter.left() + p.gutter.width() - 10.0).round();
    let start_y = origin.y + pa.top() + pa.height() * 0.5 + 6.0;
    let close_y = (origin.y + pb.top() + pb.height() * 0.5).round();
    if close_y > start_y {
        marks.back.push(egui::Shape::line_segment(
            [egui::pos2(cx, start_y), egui::pos2(cx, close_y)],
            red,
        ));
    }
    marks.back.push(egui::Shape::line_segment(
        [egui::pos2(cx, close_y), egui::pos2(cx + 6.0, close_y)],
        red,
    ));
}

/// Red box with a minus on the opening line, connected down to the closing
/// line and bending toward the brace.
fn gutter_marker(p: &PaintCtx, pa: egui::Rect, pb: egui::Rect, marks: &mut Marks) {
    let st = p.st;
    let red = rgb(st.bracket_fg);
    let origin = p.output.galley_pos;
    let cx = (p.gutter.left() + p.gutter.width() - 10.0).round();
    let open_top = origin.y + pa.top();
    let close_top = origin.y + pb.top();
    let box_rect = egui::Rect::from_center_size(
        egui::pos2(cx, open_top + pa.height() * 0.5),
        egui::vec2(13.0, 13.0),
    );
    let close_y = (close_top + pb.height() * 0.5).round();
    marks.back.push(egui::Shape::line_segment(
        [egui::pos2(cx, box_rect.bottom()), egui::pos2(cx, close_y)],
        stroke(red),
    ));
    marks.back.push(egui::Shape::line_segment(
        [egui::pos2(cx, close_y), egui::pos2(cx + 6.0, close_y)],
        stroke(red),
    ));
    marks
        .back
        .push(egui::Shape::rect_filled(box_rect, 0.0, rgb(st.bracket_bg)));
    marks
        .back
        .push(egui::Shape::rect_stroke(box_rect, 0.0, stroke(red)));
    let minus_y = box_rect.center().y.round();
    marks.back.push(egui::Shape::line_segment(
        [
            egui::pos2(box_rect.left() + 3.0, minus_y),
            egui::pos2(box_rect.right() - 3.0, minus_y),
        ],
        stroke(red),
    ));
}

/// Fallback when the gutter is hidden: connect the two braces in the text.
fn text_connector(p: &PaintCtx, pa: egui::Rect, pb: egui::Rect, marks: &mut Marks) {
    let origin = p.output.galley_pos;
    let ax = origin.x + pa.left() + p.char_w * 0.5;
    let bx = origin.x + pb.left() + p.char_w * 0.5;
    let start_y = origin.y + pa.top() + pa.height();
    let end_y = origin.y + pb.top() + pb.height() * 0.5;
    let guide = stroke(rgba(p.st.bracket_fg, 150));
    marks.back.push(egui::Shape::line_segment(
        [egui::pos2(ax, start_y), egui::pos2(ax, end_y)],
        guide,
    ));
    if (ax - bx).abs() > 1.0 {
        marks.back.push(egui::Shape::line_segment(
            [egui::pos2(ax, end_y), egui::pos2(bx, end_y)],
            guide,
        ));
    }
}

/// Outlined box around one brace character.
fn brace_box(p: &PaintCtx, idx: usize, marks: &mut Marks) {
    let r = p.output.galley.pos_from_ccursor(CCursor::new(idx));
    let origin = p.output.galley_pos;
    let rect = egui::Rect::from_min_size(
        egui::pos2(origin.x + r.left(), origin.y + r.top()),
        egui::vec2(p.char_w, r.height()),
    )
    .expand(0.5);
    let alpha = if p.st.classic_fold_markers { 36 } else { 0 };
    marks.back.push(egui::Shape::rect_filled(
        rect,
        1.0,
        rgba(p.st.bracket_fg, alpha),
    ));
    marks.back.push(egui::Shape::rect_stroke(
        rect,
        1.0,
        stroke(rgb(p.st.bracket_fg)),
    ));
}
