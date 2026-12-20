//! Theme data model: colors and typography for editor chrome, autocomplete and tabs.

/// Theme/customization data persisted in `theme.json`.
#[derive(Clone, PartialEq, Debug)]
pub struct Theme {
    // Reusable color picker palette (16 persisted slots).
    pub custom_colors: Vec<crate::model::Rgba>,
    // ---- Autocomplete popup colors ----
    pub ac_popup_bg: crate::model::Rgba,
    pub ac_popup_border: crate::model::Rgba,
    pub ac_popup_text: crate::model::Rgba,
    pub ac_selected_bg: crate::model::Rgba,
    pub ac_selected_text: crate::model::Rgba,
    pub ac_match_highlight: crate::model::Rgba,
    pub ac_color_function: crate::model::Rgba,
    pub ac_color_variable: crate::model::Rgba,
    pub ac_color_keyword: crate::model::Rgba,
    pub ac_color_type: crate::model::Rgba,
    pub ac_color_macro: crate::model::Rgba,
    // ---- Autocomplete behavior ----
    pub ac_enabled: bool,
    pub ac_min_prefix: u32,
    // ---- Autocomplete typography ----
    pub ac_font_family: String,
    pub ac_font_size: f32,
    pub ac_delay_ms: u32,
    pub ac_max_visible: u32,
    pub ac_case_sensitive: bool,
    /// "Tab", "Enter" or "Tab or Enter".
    pub ac_accept: String,
    // ---- Editor tab bar colors ----
    pub tab_bar_bg: crate::model::Rgba,
    pub tab_active_bg: crate::model::Rgba,
    pub tab_active_fg: crate::model::Rgba,
    pub tab_indicator: crate::model::Rgba,
    pub tab_inactive_bg: crate::model::Rgba,
    pub tab_inactive_fg: crate::model::Rgba,
    pub tab_hover_bg: crate::model::Rgba,
    pub tab_modified: crate::model::Rgba,
    pub tab_close: crate::model::Rgba,
    pub tab_close_hover: crate::model::Rgba,
    // ---- Editor tab bar geometry ----
    /// "Top" or "Bottom".
    pub tab_indicator_pos: String,
    pub tab_indicator_thickness: u32,
    pub tab_show_close: bool,
}

impl Theme {
    /// Creates the default dark theme settings with a 16-slot palette.
    pub fn default_dark() -> Self {
        let palette = vec![
            [0x00, 0x00, 0x00, 0xff],
            [0xff, 0xff, 0xff, 0xff],
            [0x2a, 0x30, 0x33, 0xff],
            [0xd0, 0xd8, 0xe0, 0xff],
            [0xc7, 0x92, 0xea, 0xff],
            [0x66, 0x6e, 0x7a, 0xff],
            [0xf7, 0x8c, 0x6c, 0xff],
            [0x9a, 0x9a, 0xd0, 0xff],
            [0xc3, 0xe8, 0x8d, 0xff],
            [0xf7, 0x9c, 0x5c, 0xff],
            [0xe0, 0x40, 0x40, 0xff],
            [0x90, 0x9c, 0xa8, 0xff],
            [0x3d, 0x5a, 0x80, 0xff],
            [0xf7, 0xc9, 0x48, 0xff],
            [0x4d, 0xa3, 0xff, 0xff],
            [0xff, 0x6b, 0x6b, 0xff],
        ];
        Theme {
            custom_colors: palette,
            ac_popup_bg: [0x1e, 0x22, 0x27, 0xff],
            ac_popup_border: [0x44, 0x4b, 0x52, 0xff],
            ac_popup_text: [0xd8, 0xde, 0xe6, 0xff],
            ac_selected_bg: [0x3d, 0x5a, 0x80, 0xff],
            ac_selected_text: [0xff, 0xff, 0xff, 0xff],
            ac_match_highlight: [0xf7, 0xc9, 0x48, 0xff],
            ac_color_function: [0xf7, 0x9c, 0x5c, 0xff],
            ac_color_variable: [0xd0, 0xd8, 0xe0, 0xff],
            ac_color_keyword: [0xc7, 0x92, 0xea, 0xff],
            ac_color_type: [0xc3, 0xe8, 0x8d, 0xff],
            ac_color_macro: [0xe0, 0x40, 0x40, 0xff],
            ac_enabled: true,
            ac_min_prefix: 2,
            ac_font_family: "Consolas".into(),
            ac_font_size: 12.0,
            ac_delay_ms: 0,
            ac_max_visible: 8,
            ac_case_sensitive: false,
            ac_accept: "Tab or Enter".into(),
            tab_bar_bg: [0x23, 0x28, 0x2b, 0xff],
            tab_active_bg: [0x2a, 0x30, 0x33, 0xff],
            tab_active_fg: [0xe6, 0xed, 0xf3, 0xff],
            tab_indicator: [0x4d, 0xa3, 0xff, 0xff],
            tab_inactive_bg: [0x1e, 0x23, 0x26, 0xff],
            tab_inactive_fg: [0x9a, 0xa7, 0xb4, 0xff],
            tab_hover_bg: [0x30, 0x38, 0x40, 0xff],
            tab_modified: [0xf7, 0xc9, 0x48, 0xff],
            tab_close: [0x9a, 0xa7, 0xb4, 0xff],
            tab_close_hover: [0xff, 0x6b, 0x6b, 0xff],
            tab_indicator_pos: "Top".into(),
            tab_indicator_thickness: 2,
            tab_show_close: true,
        }
    }

    /// Clamps theme values and pads the custom color palette.
    pub fn normalize(&mut self) {
        while self.custom_colors.len() < 16 {
            self.custom_colors.push([0x40, 0x48, 0x50, 0xff]);
        }
        self.custom_colors.truncate(16);
        self.ac_min_prefix = self.ac_min_prefix.clamp(1, 5);
        self.ac_font_family = if self.ac_font_family.trim().is_empty() {
            "Consolas".into()
        } else {
            self.ac_font_family.trim().to_string()
        };
        self.ac_font_size = self.ac_font_size.clamp(6.0, 40.0);
        self.ac_delay_ms = self.ac_delay_ms.min(5000);
        self.ac_max_visible = self.ac_max_visible.clamp(1, 30);
        if !matches!(self.ac_accept.as_str(), "Tab" | "Enter" | "Tab or Enter") {
            self.ac_accept = "Tab or Enter".into();
        }
        if self.tab_indicator_pos != "Bottom" {
            self.tab_indicator_pos = "Top".into();
        }
        self.tab_indicator_thickness = self.tab_indicator_thickness.clamp(1, 6);
    }
}

/// Backwards-compatible name used by the UI and tests.
pub type ThemeSettings = Theme;
