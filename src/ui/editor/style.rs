//! Colors and flags the editor needs every frame, resolved once from the
//! settings so the painting code does not touch `Settings` directly.

use super::*;

/// Memory-slot names of the layout cache of each editor pane.
pub(super) const EDITOR_PANE: &str = "editor-pane";
pub(super) const OTHER_PANE: &str = "other-view-pane";

/// Opaque-or-translucent egui color from an [`Rgba`].
pub(super) fn rgb(c: Rgba) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])
}

/// Like [`rgb`] but additionally scaled by `a` (0-255).
pub(super) fn rgba(c: Rgba, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], scale_alpha(a, c[3]))
}

/// Everything the editor pane reads from the settings.
pub(super) struct EditorStyle {
    pub size: f32,
    pub bg: Color32,
    pub dark: bool,
    pub palette: highlight::Palette,
    pub highlight_on: bool,
    pub show_scrollbars: bool,
    pub gutter_visible: bool,
    pub gutter_auto_size: bool,
    pub gutter_line_numbers: bool,
    pub gutter_start_zero: bool,
    pub gutter_leading_zeros: bool,
    pub gutter_width: f32,
    pub gutter_font_size: f32,
    pub highlight_current: bool,
    pub current_line_color: Color32,
    pub right_margin_enabled: bool,
    pub right_margin_width: f32,
    pub right_margin_color: Color32,
    pub highlight_matching: bool,
    pub show_indent_guides: bool,
    pub show_hidden_chars: bool,
    pub tab_size: usize,
    pub show_hover_hints: bool,
    pub selection_fg: Rgba,
    pub selection_bg: Rgba,
    pub line_number_fg: Rgba,
    pub breakpoint_fg: Rgba,
    pub breakpoint_bg: Rgba,
    pub error_fg: Rgba,
    pub error_bg: Rgba,
    pub active_bp_fg: Rgba,
    pub guide_fg: Rgba,
    pub hidden_fg: Rgba,
    pub bracket_fg: Rgba,
    pub bracket_bg: Rgba,
    pub fold_marker_fg: Rgba,
    pub fold_marker_bg: Rgba,
    pub fold_guide_fg: Rgba,
}

impl EditorStyle {
    /// Resolves the style for a file called `file_name`.
    pub fn from_settings(s: &Settings, file_name: &str) -> Self {
        let size = s.font_size;
        let bg_rgb = s.editor_bg();
        let dark =
            (bg_rgb[0] as u32 * 30 + bg_rgb[1] as u32 * 59 + bg_rgb[2] as u32 * 11) < 128 * 100;
        let pick = |light: [u8; 3], dark_c: [u8; 3]| if dark { dark_c } else { light };
        let red = pick([0xc0, 0x20, 0x20], [0xe0, 0x40, 0x40]);
        let pink = pick([0xff, 0xe0, 0xe0], [0x4a, 0x2b, 0x2b]);
        let current = named_color_rgba(&s.highlight_current_line_color);
        let margin = named_color_rgba(&s.right_margin_color);
        Self {
            size,
            bg: Color32::from_rgb(bg_rgb[0], bg_rgb[1], bg_rgb[2]),
            dark,
            palette: highlight::Palette::from_settings(s),
            highlight_on: s.highlights_file(file_name),
            show_scrollbars: s.show_scrollbars,
            gutter_visible: s.gutter_visible,
            gutter_auto_size: s.gutter_auto_size,
            gutter_line_numbers: s.gutter_line_numbers,
            gutter_start_zero: s.gutter_start_zero,
            gutter_leading_zeros: s.gutter_leading_zeros,
            gutter_width: s.gutter_width.max(1) as f32,
            gutter_font_size: if s.gutter_custom_font {
                s.gutter_font_size
            } else {
                size
            },
            highlight_current: s.highlight_current_line,
            current_line_color: rgba(current, if dark { 60 } else { 32 }),
            right_margin_enabled: s.right_margin_enabled,
            right_margin_width: s.right_margin_width as f32,
            right_margin_color: rgba(margin, if dark { 140 } else { 90 }),
            highlight_matching: s.highlight_matching,
            show_indent_guides: s.show_indent_guides,
            show_hidden_chars: s.show_hidden_chars,
            tab_size: s.tab_size.max(1) as usize,
            show_hover_hints: s.show_mouseover_hints,
            selection_fg: s.element_fg("Selection", pick([0, 0, 0], [0xd0, 0xe8, 0xff])),
            selection_bg: s.element_bg("Selection", pick([0xad, 0xd6, 0xff], [0x3d, 0x5a, 0x80])),
            line_number_fg: s
                .element_fg("Line Numbers", pick([0x60, 0x6c, 0x7a], [0x90, 0x9c, 0xa8])),
            breakpoint_fg: s.element_fg("Breakpoint", red),
            breakpoint_bg: s.element_bg("Breakpoint", pink),
            error_fg: s.element_fg("Error Line", red),
            error_bg: s.element_bg("Error Line", pink),
            active_bp_fg: s.element_fg("Active Breakpoint", [0x30, 0x60, 0xd0]),
            guide_fg: s.element_fg("Indent Guide", pick([0x60, 0x6c, 0x7a], [0xa8, 0xbc, 0xd0])),
            hidden_fg: s.element_fg("Hidden Chars", pick([0x60, 0x6c, 0x78], [0x9a, 0xa8, 0xb8])),
            bracket_fg: s.element_fg("Matching Bracket", [0xc0, 0x00, 0x00]),
            bracket_bg: s.element_bg("Matching Bracket", [0xff, 0xff, 0xff]),
            fold_marker_fg: s.element_fg(
                "Fold Marker",
                pick([0x60, 0x6c, 0x7a], [0x9a, 0xa8, 0xb8]),
            ),
            fold_marker_bg: s.element_bg(
                "Fold Marker",
                pick([0xe6, 0xeb, 0xf0], [0x3a, 0x42, 0x48]),
            ),
            fold_guide_fg: s.element_fg(
                "Fold Guide",
                pick([0xb0, 0xb8, 0xc0], [0x60, 0x6c, 0x78]),
            ),
        }
    }

    /// Background of a diagnostic of the given severity.
    pub fn diag_bg(&self, severity: Severity) -> Color32 {
        match severity {
            Severity::Error => rgba(self.error_bg, 120),
            other => severity_bg(other),
        }
    }

    /// Foreground (strip / underline) color of a diagnostic.
    pub fn diag_fg(&self, severity: Severity) -> Color32 {
        match severity {
            Severity::Error => rgb(self.error_fg),
            other => severity_color(other),
        }
    }

    /// Color of text when syntax highlighting is switched off.
    pub fn plain_text(&self) -> Color32 {
        if self.dark {
            Color32::from_rgb(0xd0, 0xd8, 0xe0)
        } else {
            Color32::BLACK
        }
    }

    /// Scroll bar visibility from the "show scrollbars" option.
    pub fn scroll_visibility(&self) -> egui::containers::scroll_area::ScrollBarVisibility {
        use egui::containers::scroll_area::ScrollBarVisibility as V;
        if self.show_scrollbars {
            V::VisibleWhenNeeded
        } else {
            V::AlwaysHidden
        }
    }

    /// Width in pixels of the line-number gutter for `digit_count` digits.
    pub fn gutter_px(&self, digit_count: usize) -> f32 {
        if self.gutter_visible {
            (self.size * 0.65 * digit_count as f32 * self.gutter_width + 32.0).max(38.0)
        } else {
            0.0
        }
    }

    /// Number of digits reserved for line numbers in a text of `lines` lines.
    pub fn digit_count(&self, lines: usize) -> usize {
        if self.gutter_auto_size {
            lines.saturating_sub(1).to_string().len().max(3)
        } else {
            4
        }
    }

    /// Drops the remembered layouts (a closed big file would otherwise stay
    /// in memory) and hands the memory back to the OS if there was one.
    pub fn clear_layout_cache(ctx: &egui::Context, panes: &[&str]) {
        type Slot = (u64, std::sync::Arc<egui::Galley>);
        let mut had_cache = false;
        for pane in panes {
            let slot = egui::Id::new(pane).with("galley-cache");
            ctx.data_mut(|d| {
                had_cache |= d.get_temp::<Slot>(slot).is_some();
                d.remove::<Slot>(slot);
            });
        }
        if had_cache {
            crate::memory::release_unused();
        }
    }

    /// Hash of everything that changes how `code` is laid out.
    fn layout_key(&self, ui: &egui::Ui, code: &str) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        code.hash(&mut h);
        self.size.to_bits().hash(&mut h);
        self.highlight_on.hash(&mut h);
        self.palette.fingerprint().hash(&mut h);
        highlight::font_epoch().hash(&mut h);
        ui.ctx().pixels_per_point().to_bits().hash(&mut h);
        h.finish()
    }

    /// Syntax-highlighting layouter for the text edit.
    ///
    /// The finished layout is remembered per `salt` (one per editor pane) and
    /// reused until the text, colors, font or scale change, so repaints
    /// caused by mouse movement do not re-highlight the whole file.
    pub fn layouter(
        &self,
        salt: egui::Id,
    ) -> impl FnMut(&egui::Ui, &str, f32) -> std::sync::Arc<egui::Galley> + '_ {
        move |ui, code, _wrap| {
            let key = self.layout_key(ui, code);
            let slot = salt.with("galley-cache");
            let cached: Option<(u64, std::sync::Arc<egui::Galley>)> =
                ui.ctx().data(|d| d.get_temp(slot));
            if let Some((cached_key, galley)) = cached {
                if cached_key == key {
                    return galley;
                }
            }
            let font = highlight::editor_font(self.size);
            let job = if self.highlight_on {
                highlight::highlight_with(code, font, &self.palette)
            } else {
                egui::text::LayoutJob::simple(
                    code.to_owned(),
                    font,
                    self.plain_text(),
                    f32::INFINITY,
                )
            };
            let galley = ui.fonts(|f| f.layout_job(job));
            ui.ctx()
                .data_mut(|d| d.insert_temp(slot, (key, galley.clone())));
            galley
        }
    }
}
