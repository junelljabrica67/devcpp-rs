//! Pure color helpers and conversions shared by models and widgets.

/// Red, green, blue and alpha (opacity); alpha 255 is fully opaque.
pub type Rgba = [u8; 4];

/// Makes an opaque RGBA color from an RGB triple.
pub fn opaque(rgb: [u8; 3]) -> Rgba {
    [rgb[0], rgb[1], rgb[2], 255]
}

/// Multiplies a base alpha by a color's own opacity (both 0-255).
pub fn scale_alpha(base: u8, color_alpha: u8) -> u8 {
    ((base as u16 * color_alpha as u16 + 127) / 255) as u8
}

/// Drops the alpha channel of a color.
pub fn rgb_of(c: Rgba) -> [u8; 3] {
    [c[0], c[1], c[2]]
}

/// Parses a 6-digit (opaque) or 8-digit (with alpha) hex color; `#` is optional.
pub fn parse_hex_rgba(text: &str) -> Option<Rgba> {
    let t = text.trim().trim_start_matches('#');
    match t.len() {
        6 => parse_hex(t).map(opaque),
        8 => {
            let rgb = parse_hex(&t[0..6])?;
            let a = u8::from_str_radix(&t[6..8], 16).ok()?;
            Some([rgb[0], rgb[1], rgb[2], a])
        }
        _ => None,
    }
}

/// Formats a color as lowercase hex without `#`: 6 digits when opaque, else 8.
pub fn hex_rgba(c: Rgba) -> String {
    if c[3] == 255 {
        format!("{:02x}{:02x}{:02x}", c[0], c[1], c[2])
    } else {
        format!("{:02x}{:02x}{:02x}{:02x}", c[0], c[1], c[2], c[3])
    }
}

/// Resolves a named color or 6/8-digit hex string into RGBA.
pub fn named_color_rgba(name: &str) -> Rgba {
    if let Some(c) = parse_hex_rgba(name) {
        return c;
    }
    opaque(named_color(name))
}

/// Returns the color name when opaque and known, else `#RRGGBB` or `#RRGGBBAA`.
pub fn color_choice_name_rgba(c: Rgba) -> String {
    if c[3] == 255 {
        color_choice_name(rgb_of(c))
    } else {
        format!("#{:02X}{:02X}{:02X}{:02X}", c[0], c[1], c[2], c[3])
    }
}

const COLOR_CHOICES: &[(&str, [u8; 3])] = &[
    ("Black", [0, 0, 0]),
    ("White", [255, 255, 255]),
    ("Red", [220, 30, 30]),
    ("Green", [0, 160, 0]),
    ("Blue", [0, 0, 220]),
    ("Yellow", [230, 220, 0]),
    ("Cyan", [0, 200, 220]),
    ("Magenta", [220, 0, 220]),
    ("Gray", [128, 128, 128]),
];

/// Returns the named color or hex text for an RGB value.
pub fn color_choice_name(rgb: [u8; 3]) -> String {
    COLOR_CHOICES.iter().find(|(_, c)| *c == rgb).map_or_else(
        || format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]),
        |(n, _)| (*n).to_string(),
    )
}

/// Resolves a named color or hex string into an RGB triple.
pub fn named_color(name: &str) -> [u8; 3] {
    if let Some((_, c)) = COLOR_CHOICES
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(name))
    {
        return *c;
    }
    let trimmed = name.trim().trim_start_matches('#');
    if let Some(c) = parse_hex(trimmed) {
        return c;
    }
    [128, 128, 128]
}

/// Converts an RGB triple to hue, saturation and value percentages.
pub fn rgb_to_hsv(rgb: [u8; 3]) -> (f32, f32, f32) {
    let r = rgb[0] as f32 / 255.0;
    let g = rgb[1] as f32 / 255.0;
    let b = rgb[2] as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let h = if d <= 1e-6 {
        0.0
    } else if max == r {
        60.0 * (((g - b) / d) % 6.0)
    } else if max == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    let h = if h < 0.0 { h + 360.0 } else { h };
    let s = if max <= 1e-6 { 0.0 } else { d / max * 100.0 };
    (h, s, max * 100.0)
}

/// Converts hue, saturation and value percentages to RGB.
pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [u8; 3] {
    let h = h.rem_euclid(360.0);
    let s = (s / 100.0).clamp(0.0, 1.0);
    let v = (v / 100.0).clamp(0.0, 1.0);
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match (h / 60.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    [
        ((r + m) * 255.0).round() as u8,
        ((g + m) * 255.0).round() as u8,
        ((b + m) * 255.0).round() as u8,
    ]
}

/// Parses a 6-digit hex color string without the leading `#`.
pub fn parse_hex(text: &str) -> Option<[u8; 3]> {
    let t = text.trim();
    if t.len() != 6 {
        return None;
    }
    Some([
        u8::from_str_radix(&t[0..2], 16).ok()?,
        u8::from_str_radix(&t[2..4], 16).ok()?,
        u8::from_str_radix(&t[4..6], 16).ok()?,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_and_named_colors_round_trip() {
        assert_eq!(parse_hex("#ff00aa"), None);
        assert_eq!(parse_hex("ff00aa"), Some([255, 0, 170]));
        assert_eq!(named_color("#0a141e"), [10, 20, 30]);
        assert_eq!(named_color("blue"), [0, 0, 220]);
        assert_eq!(color_choice_name([0, 0, 220]), "Blue");
        assert_eq!(color_choice_name([10, 20, 30]), "#0A141E");
        assert_eq!(named_color(&color_choice_name([10, 20, 30])), [10, 20, 30]);
    }

    #[test]
    fn rgba_hex_accepts_six_or_eight_digits_and_round_trips() {
        assert_eq!(parse_hex_rgba("#ff00aa"), Some([255, 0, 170, 255]));
        assert_eq!(parse_hex_rgba("ff00aa80"), Some([255, 0, 170, 128]));
        assert_eq!(parse_hex_rgba("ff00a"), None);
        assert_eq!(hex_rgba([255, 0, 170, 255]), "ff00aa");
        assert_eq!(hex_rgba([255, 0, 170, 128]), "ff00aa80");
        assert_eq!(named_color_rgba("blue"), [0, 0, 220, 255]);
        assert_eq!(named_color_rgba("#0a141e40"), [10, 20, 30, 64]);
        assert_eq!(color_choice_name_rgba([0, 0, 220, 255]), "Blue");
        assert_eq!(color_choice_name_rgba([10, 20, 30, 64]), "#0A141E40");
        assert_eq!(
            named_color_rgba(&color_choice_name_rgba([10, 20, 30, 64])),
            [10, 20, 30, 64]
        );
    }

    #[test]
    fn rgb_hsv_round_trips_primary_and_mixed_colors() {
        for rgb in [
            [0, 0, 0],
            [255, 255, 255],
            [255, 0, 0],
            [0, 255, 0],
            [0, 0, 255],
            [12, 34, 56],
            [200, 150, 100],
            [0, 128, 128],
            [128, 128, 128],
        ] {
            let (h, s, v) = rgb_to_hsv(rgb);
            let back = hsv_to_rgb(h, s, v);
            for i in 0..3 {
                assert!(
                    (back[i] as i32 - rgb[i] as i32).abs() <= 1,
                    "{rgb:?} -> {back:?}"
                );
            }
        }
    }

    #[test]
    fn hsv_slider_extremes_produce_valid_rgb() {
        assert_eq!(hsv_to_rgb(0.0, 0.0, 0.0), [0, 0, 0]);
        assert_eq!(hsv_to_rgb(720.0, 100.0, 100.0), [255, 0, 0]);
        assert_eq!(hsv_to_rgb(240.0, 100.0, 100.0), [0, 0, 255]);
        assert_eq!(hsv_to_rgb(120.0, 50.0, 100.0), [128, 255, 128]);
        let (h, s, v) = rgb_to_hsv([128, 128, 128]);
        assert!(s.abs() < 0.01 && (v - 50.2).abs() < 0.2);
        let _ = h;
    }
}
