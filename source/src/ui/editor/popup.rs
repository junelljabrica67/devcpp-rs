//! The code completion popup drawn over the editor.

use super::*;

struct PopupColors {
    bg: Color32,
    border: Color32,
    text: Color32,
    weak: Color32,
    selected_bg: Color32,
    selected_text: Color32,
}

impl PopupColors {
    fn from_theme(ac: &ThemeSettings) -> Self {
        let text = rgb(ac.ac_popup_text);
        Self {
            bg: rgb(ac.ac_popup_bg),
            border: rgb(ac.ac_popup_border),
            text,
            weak: text.gamma_multiply(0.78),
            selected_bg: rgb(ac.ac_selected_bg),
            selected_text: rgb(ac.ac_selected_text),
        }
    }
}

/// Top-left corner of the popup, kept on screen.
fn popup_position(anchor: egui::Pos2, screen: egui::Rect) -> egui::Pos2 {
    let x = anchor.x.min((screen.right() - 480.0).max(screen.left()));
    let y = if anchor.y + 280.0 > screen.bottom() {
        (anchor.y - 280.0).max(screen.top())
    } else {
        anchor.y
    };
    egui::pos2(x, y)
}

/// What the pointer did to the candidate list this frame.
#[derive(Default)]
struct ListEvents {
    hovered: Option<usize>,
    accepted: Option<usize>,
}

fn paint_candidates(
    ui: &mut egui::Ui,
    popup: &CompletionPopup,
    colors: &PopupColors,
    font: &egui::FontId,
    ac: &ThemeSettings,
    row_h: f32,
) -> ListEvents {
    let mut events = ListEvents::default();
    for (i, c) in popup.candidates.iter().enumerate() {
        let (rect, r) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), row_h),
            egui::Sense::click(),
        );
        let selected = i == popup.selected;
        if selected {
            ui.painter().rect_filled(rect, 2.0_f32, colors.selected_bg);
        } else if r.hovered() {
            ui.painter()
                .rect_filled(rect, 2.0_f32, colors.selected_bg.gamma_multiply(0.45));
        }
        let job = completion::item_layout_job(c, &popup.prefix, selected, font.clone(), ac);
        let galley = ui.fonts(|f| f.layout_job(job));
        let at = egui::pos2(rect.left() + 6.0, rect.center().y - galley.size().y * 0.5);
        ui.painter().galley(
            at,
            galley,
            if selected {
                colors.selected_text
            } else {
                colors.text
            },
        );
        if r.hovered() {
            events.hovered = Some(i);
        }
        if r.clicked() {
            events.accepted = Some(i);
        }
    }
    events
}

fn paint_details(
    ui: &mut egui::Ui,
    c: &Completion,
    colors: &PopupColors,
    font: &egui::FontId,
    show_details: bool,
    accept_text: &str,
) {
    ui.separator();
    if show_details {
        let sig = if c.signature.is_empty() {
            c.label.clone()
        } else {
            c.signature.clone()
        };
        ui.label(
            egui::RichText::new(sig)
                .font(font.clone())
                .color(colors.text)
                .strong(),
        );
        let desc = if c.description.is_empty() {
            c.kind.label().to_string()
        } else {
            c.description.clone()
        };
        ui.label(
            egui::RichText::new(desc)
                .font(font.clone())
                .color(colors.weak),
        );
    }
    let footer = format!("{} · {accept_text} · Esc closes", c.kind.label());
    ui.label(
        egui::RichText::new(footer)
            .font(font.clone())
            .color(colors.weak),
    );
}

impl App {
    /// Draws the code completion popup over the editor.
    pub(crate) fn completion_popup(&mut self, ctx: &egui::Context) {
        let Some(mut popup) = self.completion.take() else {
            return;
        };
        let ac = self.settings.theme_config.clone();
        let show_details = self.settings.completion_show_details;
        let pos = popup_position(popup.anchor, ctx.screen_rect());
        let font = highlight::popup_font(ac.ac_font_size.clamp(6.0, 40.0));
        let colors = PopupColors::from_theme(&ac);
        let max_visible = ac.ac_max_visible.clamp(1, 15) as usize;
        let accept_text = crate::ui::editor_options::previews::accept_hint(&ac).to_string();
        let mut events = ListEvents::default();
        egui::Area::new(egui::Id::new("completion_popup"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos)
            .show(ctx, |ui| {
                egui::Frame::none()
                    .fill(colors.bg)
                    .stroke(egui::Stroke::new(1.0_f32, colors.border))
                    .inner_margin(6.0)
                    .show(ui, |ui| {
                        ui.set_min_width(360.0);
                        ui.set_max_width(480.0);
                        let row_h = ui.fonts(|f| f.row_height(&font)).max(ac.ac_font_size + 4.0);
                        egui::ScrollArea::vertical()
                            .max_height(row_h * max_visible as f32 + 4.0)
                            .show(ui, |ui| {
                                events = paint_candidates(ui, &popup, &colors, &font, &ac, row_h);
                            });
                        if let Some(c) = popup.candidates.get(popup.selected) {
                            paint_details(ui, c, &colors, &font, show_details, &accept_text);
                        }
                    });
            });
        if let Some(i) = events.hovered {
            popup.selected = i;
        }
        if let Some(i) = events.accepted {
            popup.selected = i;
            self.completion = Some(popup);
            self.accept_completion();
        } else {
            self.completion = Some(popup);
        }
    }
}
