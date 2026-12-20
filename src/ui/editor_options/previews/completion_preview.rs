//! Live preview of the autocomplete popup: a sample editor with the typed
//! prefix, and the popup drawn below it from the current settings.

use super::*;

/// Returns the accept-key hint text for the autocomplete popup.
pub(crate) fn accept_hint(theme: &settings::ThemeSettings) -> &'static str {
    match theme.ac_accept.as_str() {
        "Tab" => "Tab inserts",
        "Enter" => "Enter inserts",
        _ => "Tab/Enter inserts",
    }
}

fn color(c: Rgba) -> egui::Color32 {
    egui::Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])
}

/// The sample code, the typed prefix and the suggestions it produces.
struct Sample {
    prefix: String,
    lines: Vec<String>,
    candidates: Vec<completion::Completion>,
    min_prefix: usize,
}

impl Sample {
    fn build(s: &settings::Settings, focus_item: Option<usize>) -> Self {
        let ac = &s.theme_config;
        let min_prefix = ac.ac_min_prefix.clamp(1, 5) as usize;
        let want = min_prefix.max(2);
        let prefix: String = focus_item
            .and_then(|i| s.custom_completions.get(i))
            .or_else(|| s.custom_completions.first())
            .filter(|c| !c.label.trim().is_empty())
            .map(|c| c.label.chars().take(want).collect::<String>())
            .unwrap_or_else(|| "string".chars().take(want).collect());
        let mut lines: Vec<String> = LIVE_SAMPLE[..8].iter().map(|l| (*l).to_string()).collect();
        lines.push(format!("    {prefix}"));
        lines.push("}".to_string());
        let typed_code = lines[..lines.len() - 1].join("\n");
        let at = typed_code.chars().count();
        let ctx = completion::context_at(&typed_code, at);
        let files = vec![("preview.cpp".to_string(), LIVE_SAMPLE.join("\n"))];
        let candidates = if ac.ac_enabled
            && prefix.chars().count() >= min_prefix
            && !completion::in_comment_or_string(&typed_code, at)
        {
            completion::suggest_in_context_with_settings(&files, &ctx, false, s)
        } else {
            Vec::new()
        };
        Self {
            prefix,
            lines,
            candidates,
            min_prefix,
        }
    }

    fn cursor_row(&self) -> usize {
        self.lines.len() - 2
    }
}

/// Paints the popup box and its contents.
struct PopupPainter<'a> {
    ui: &'a egui::Ui,
    clip: egui::Painter,
    popup_rect: egui::Rect,
    s: &'a settings::Settings,
    sample: &'a Sample,
    font: egui::FontId,
    row_h: f32,
    max_visible: usize,
    text: egui::Color32,
    weak: egui::Color32,
}

impl<'a> PopupPainter<'a> {
    fn left_text(&self, y: f32, align: egui::Align2, text: impl ToString, color: egui::Color32) {
        self.clip.text(
            egui::pos2(self.popup_rect.left() + 6.0, y),
            align,
            text.to_string(),
            self.font.clone(),
            color,
        );
    }

    fn paint_frame(&self) {
        let ac = &self.s.theme_config;
        let painter = self.ui.painter_at(self.popup_rect.expand(4.0));
        let shadow = self.popup_rect.translate(egui::vec2(2.0, 2.0));
        painter.rect_filled(shadow, 4.0, egui::Color32::from_black_alpha(45));
        painter.rect_filled(self.popup_rect, 4.0, color(ac.ac_popup_bg));
        painter.rect_stroke(
            self.popup_rect,
            4.0,
            egui::Stroke::new(1.0_f32, color(ac.ac_popup_border)),
        );
    }

    fn paint_message(&self, y: f32) {
        let ac = &self.s.theme_config;
        let message = if !ac.ac_enabled {
            "Autocomplete is disabled".to_string()
        } else if self.sample.prefix.chars().count() < self.sample.min_prefix {
            format!(
                "Keep typing: trigger after {} characters",
                self.sample.min_prefix
            )
        } else {
            format!("No completions match \"{}\"", self.sample.prefix)
        };
        self.left_text(
            y + self.row_h * 0.5,
            egui::Align2::LEFT_CENTER,
            message,
            self.weak,
        );
    }

    /// Draws the suggestion rows and returns the y below them.
    fn paint_items(&self, mut y: f32) -> f32 {
        let ac = &self.s.theme_config;
        for (i, cand) in self
            .sample
            .candidates
            .iter()
            .take(self.max_visible)
            .enumerate()
        {
            let row = egui::Rect::from_min_size(
                egui::pos2(self.popup_rect.left() + 3.0, y),
                egui::vec2(self.popup_rect.width() - 6.0, self.row_h),
            );
            if i == 0 {
                self.clip.rect_filled(row, 2.0, color(ac.ac_selected_bg));
            }
            let job = completion::item_layout_job(
                cand,
                &self.sample.prefix,
                i == 0,
                self.font.clone(),
                ac,
            );
            let galley = self.ui.fonts(|f| f.layout_job(job));
            let ty = y + ((self.row_h - galley.size().y) * 0.5).max(0.0);
            let fg = if i == 0 {
                color(ac.ac_selected_text)
            } else {
                self.text
            };
            self.clip
                .galley(egui::pos2(row.left() + 5.0, ty), galley, fg);
            y += self.row_h;
        }
        let hidden = self
            .sample
            .candidates
            .len()
            .saturating_sub(self.max_visible);
        if hidden > 0 {
            self.clip.text(
                egui::pos2(self.popup_rect.right() - 6.0, y - self.row_h * 0.5),
                egui::Align2::RIGHT_CENTER,
                format!("+{hidden} more"),
                self.font.clone(),
                self.weak,
            );
        }
        y
    }

    fn paint_details(&self, mut y: f32) {
        let Some(cand) = self.sample.candidates.first() else {
            return;
        };
        y += 2.0;
        let border = color(self.s.theme_config.ac_popup_border);
        self.clip.line_segment(
            [
                egui::pos2(self.popup_rect.left() + 5.0, y),
                egui::pos2(self.popup_rect.right() - 5.0, y),
            ],
            egui::Stroke::new(1.0_f32, border),
        );
        y += 4.0;
        let sig = if cand.signature.is_empty() {
            cand.label.clone()
        } else {
            cand.signature.clone()
        };
        self.left_text(y, egui::Align2::LEFT_TOP, sig, self.text);
        let desc = if cand.description.is_empty() {
            cand.kind.label().to_string()
        } else {
            cand.description.clone()
        };
        self.left_text(y + self.row_h, egui::Align2::LEFT_TOP, desc, self.weak);
    }

    fn paint_footer(&self) {
        let ac = &self.s.theme_config;
        let shown = self.sample.candidates.len().min(self.max_visible);
        let footer = if !ac.ac_enabled {
            "Disabled in Editor Options > Autocomplete".to_string()
        } else if self.s.completion_show_details {
            format!("{} · Esc closes", accept_hint(ac))
        } else {
            format!("{shown} shown · {}", accept_hint(ac))
        };
        self.clip.text(
            egui::pos2(
                self.popup_rect.right() - 6.0,
                self.popup_rect.bottom() - 4.0,
            ),
            egui::Align2::RIGHT_BOTTOM,
            footer,
            self.font.clone(),
            self.weak,
        );
    }

    fn paint(&self) {
        self.paint_frame();
        let y = self.popup_rect.top() + 4.0;
        if !self.s.theme_config.ac_enabled || self.sample.candidates.is_empty() {
            self.paint_message(y);
        } else {
            let below = self.paint_items(y);
            if self.s.completion_show_details {
                self.paint_details(below);
            }
        }
        self.paint_footer();
    }
}

/// Draws the live autocomplete preview.
pub(crate) fn completion_preview(
    ui: &mut egui::Ui,
    s: &settings::Settings,
    width: f32,
    focus_item: Option<usize>,
) {
    let ac = &s.theme_config;
    let sample = Sample::build(s, focus_item);

    let font_size = preview_font_size(s);
    let code_font = highlight::editor_font(font_size);
    let code_row_h = ui.fonts(|f| f.row_height(&code_font)).max(font_size + 2.0);
    let popup_font_size = ac.ac_font_size.clamp(6.0, 40.0);
    let popup_font = highlight::popup_font(popup_font_size);
    let row_h = ui
        .fonts(|f| f.row_height(&popup_font))
        .max(popup_font_size + 4.0);
    let max_visible = ac.ac_max_visible.clamp(1, 15) as usize;
    let has_items = !sample.candidates.is_empty();
    let list_h = if has_items {
        sample.candidates.len().min(max_visible) as f32 * row_h
    } else {
        row_h
    };
    let details_h = if s.completion_show_details && has_items {
        row_h * 2.0 + 8.0
    } else {
        0.0
    };
    let popup_h = 8.0 + list_h + details_h + 18.0;
    let code_h = 12.0 + sample.lines.len() as f32 * code_row_h;

    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(width, code_h + 8.0 + popup_h),
        egui::Sense::hover(),
    );
    let line_refs: Vec<&str> = sample.lines.iter().map(String::as_str).collect();
    let cursor = Some((sample.cursor_row(), sample.prefix.chars().count()));
    paint_editor_preview(ui, rect, s, &line_refs, false, cursor);

    let popup_rect = egui::Rect::from_min_size(
        egui::pos2(rect.left() + 6.0, rect.top() + code_h + 2.0),
        egui::vec2(rect.width() - 12.0, popup_h),
    );
    let text = color(ac.ac_popup_text);
    PopupPainter {
        ui,
        clip: ui.painter_at(popup_rect),
        popup_rect,
        s,
        sample: &sample,
        font: popup_font,
        row_h,
        max_visible,
        text,
        weak: text.gamma_multiply(0.78),
    }
    .paint();
}
