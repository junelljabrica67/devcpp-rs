//! Theme JSON serialization and parsing (data only, no file access).

use crate::model::{hex_rgba, parse_hex_rgba, Rgba, Theme};

impl Theme {
    /// Serializes the theme to one self-contained JSON document.
    pub fn to_json(&self) -> String {
        let c = |rgb: Rgba| format!("\"#{}\"", hex_rgba(rgb));
        let mut out = String::from("{\n  \"version\": 1,\n  \"custom_colors\": [");
        for (i, rgb) in self.custom_colors.iter().enumerate().take(16) {
            if i > 0 {
                out.push_str(", ");
            }
            out.push_str(&c(*rgb));
        }
        out.push_str("],\n  \"autocomplete\": {\n");
        let fields = [
            ("popup_bg", self.ac_popup_bg),
            ("popup_border", self.ac_popup_border),
            ("popup_text", self.ac_popup_text),
            ("selected_bg", self.ac_selected_bg),
            ("selected_text", self.ac_selected_text),
            ("match_highlight", self.ac_match_highlight),
            ("function", self.ac_color_function),
            ("variable", self.ac_color_variable),
            ("keyword", self.ac_color_keyword),
            ("class_struct", self.ac_color_type),
            ("macro", self.ac_color_macro),
        ];
        for (name, rgb) in fields {
            out.push_str(&format!("    \"{name}\": {},\n", c(rgb)));
        }
        out.push_str(&format!(
            "    \"enabled\": {},\n    \"min_prefix\": {},\n    \"font_family\": \"{}\",\n    \"font_size\": {},\n    \"delay_ms\": {},\n    \"max_visible\": {},\n    \"case_sensitive\": {},\n    \"accept\": \"{}\"\n  }},\n",
            self.ac_enabled, self.ac_min_prefix,
            json_escape(&self.ac_font_family), self.ac_font_size, self.ac_delay_ms,
            self.ac_max_visible, self.ac_case_sensitive, json_escape(&self.ac_accept)));
        out.push_str("  \"tabs\": {\n");
        let tfields = [
            ("bar_bg", self.tab_bar_bg),
            ("active_bg", self.tab_active_bg),
            ("active_text", self.tab_active_fg),
            ("active_indicator", self.tab_indicator),
            ("inactive_bg", self.tab_inactive_bg),
            ("inactive_text", self.tab_inactive_fg),
            ("hover_bg", self.tab_hover_bg),
            ("modified_indicator", self.tab_modified),
            ("close_button", self.tab_close),
            ("close_button_hover", self.tab_close_hover),
        ];
        for (name, rgb) in tfields {
            out.push_str(&format!("    \"{name}\": {},\n", c(rgb)));
        }
        out.push_str(&format!(
            "    \"indicator_position\": \"{}\",\n    \"indicator_thickness\": {},\n    \"show_close_button\": {}\n  }}\n}}\n",
            json_escape(&self.tab_indicator_pos), self.tab_indicator_thickness, self.tab_show_close));
        out
    }

    /// Parses a theme JSON document into theme settings.
    pub fn from_json(text: &str) -> Option<Self> {
        let value = JsonParser::new(text).parse()?;
        let obj = value.as_obj()?;
        let mut t = Theme::default_dark();
        if let Some(arr) = json_get(obj, "custom_colors").and_then(|v| v.as_arr()) {
            t.custom_colors = arr
                .iter()
                .map(|v| v.as_color().unwrap_or([0x40, 0x48, 0x50, 0xff]))
                .collect();
        }
        let ac = json_get(obj, "autocomplete").and_then(|v| v.as_obj());
        if let Some(ac) = ac {
            let rgb = |k: &str, d: Rgba| json_get(ac, k).and_then(|v| v.as_color()).unwrap_or(d);
            t.ac_popup_bg = rgb("popup_bg", t.ac_popup_bg);
            t.ac_popup_border = rgb("popup_border", t.ac_popup_border);
            t.ac_popup_text = rgb("popup_text", t.ac_popup_text);
            t.ac_selected_bg = rgb("selected_bg", t.ac_selected_bg);
            t.ac_selected_text = rgb("selected_text", t.ac_selected_text);
            t.ac_match_highlight = rgb("match_highlight", t.ac_match_highlight);
            t.ac_color_function = rgb("function", t.ac_color_function);
            t.ac_color_variable = rgb("variable", t.ac_color_variable);
            t.ac_color_keyword = rgb("keyword", t.ac_color_keyword);
            t.ac_color_type = rgb("class_struct", t.ac_color_type);
            t.ac_color_macro = rgb("macro", t.ac_color_macro);
            if let Some(v) = json_get(ac, "enabled").and_then(|v| v.as_bool()) {
                t.ac_enabled = v;
            }
            if let Some(v) = json_get(ac, "min_prefix").and_then(|v| v.as_f64()) {
                t.ac_min_prefix = v.max(1.0) as u32;
            }
            if let Some(v) = json_get(ac, "font_family").and_then(|v| v.as_str()) {
                t.ac_font_family = v.to_string();
            }
            if let Some(v) = json_get(ac, "font_size").and_then(|v| v.as_f64()) {
                t.ac_font_size = v as f32;
            }
            if let Some(v) = json_get(ac, "delay_ms").and_then(|v| v.as_f64()) {
                t.ac_delay_ms = v.max(0.0) as u32;
            }
            if let Some(v) = json_get(ac, "max_visible").and_then(|v| v.as_f64()) {
                t.ac_max_visible = v.max(1.0) as u32;
            }
            if let Some(v) = json_get(ac, "case_sensitive").and_then(|v| v.as_bool()) {
                t.ac_case_sensitive = v;
            }
            if let Some(v) = json_get(ac, "accept").and_then(|v| v.as_str()) {
                t.ac_accept = v.to_string();
            }
        }
        if let Some(tabs) = json_get(obj, "tabs").and_then(|v| v.as_obj()) {
            let rgb = |k: &str, d: Rgba| json_get(tabs, k).and_then(|v| v.as_color()).unwrap_or(d);
            t.tab_bar_bg = rgb("bar_bg", t.tab_bar_bg);
            t.tab_active_bg = rgb("active_bg", t.tab_active_bg);
            t.tab_active_fg = rgb("active_text", t.tab_active_fg);
            t.tab_indicator = rgb("active_indicator", t.tab_indicator);
            t.tab_inactive_bg = rgb("inactive_bg", t.tab_inactive_bg);
            t.tab_inactive_fg = rgb("inactive_text", t.tab_inactive_fg);
            t.tab_hover_bg = rgb("hover_bg", t.tab_hover_bg);
            t.tab_modified = rgb("modified_indicator", t.tab_modified);
            t.tab_close = rgb("close_button", t.tab_close);
            t.tab_close_hover = rgb("close_button_hover", t.tab_close_hover);
            if let Some(v) = json_get(tabs, "indicator_position").and_then(|v| v.as_str()) {
                t.tab_indicator_pos = v.to_string();
            }
            if let Some(v) = json_get(tabs, "indicator_thickness").and_then(|v| v.as_f64()) {
                t.tab_indicator_thickness = v.max(1.0) as u32;
            }
            if let Some(v) = json_get(tabs, "show_close_button").and_then(|v| v.as_bool()) {
                t.tab_show_close = v;
            }
        }
        t.normalize();
        Some(t)
    }
}

fn json_escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

#[derive(Debug)]
enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    fn as_obj(&self) -> Option<&[(String, Json)]> {
        match self {
            Json::Obj(v) => Some(v),
            _ => None,
        }
    }
    fn as_arr(&self) -> Option<&[Json]> {
        match self {
            Json::Arr(v) => Some(v),
            _ => None,
        }
    }
    fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }
    fn as_f64(&self) -> Option<f64> {
        match self {
            Json::Num(n) => Some(*n),
            _ => None,
        }
    }
    fn as_bool(&self) -> Option<bool> {
        match self {
            Json::Bool(b) => Some(*b),
            _ => None,
        }
    }
    fn as_color(&self) -> Option<Rgba> {
        self.as_str().and_then(parse_hex_rgba)
    }
}

fn json_get<'a>(obj: &'a [(String, Json)], key: &str) -> Option<&'a Json> {
    obj.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

struct JsonParser<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> JsonParser<'a> {
    fn new(s: &'a str) -> Self {
        JsonParser {
            b: s.as_bytes(),
            i: 0,
        }
    }
    fn ws(&mut self) {
        while self.i < self.b.len() && self.b[self.i].is_ascii_whitespace() {
            self.i += 1;
        }
    }
    fn parse(&mut self) -> Option<Json> {
        self.ws();
        let v = self.value()?;
        self.ws();
        if self.i == self.b.len() {
            Some(v)
        } else {
            None
        }
    }
    fn value(&mut self) -> Option<Json> {
        self.ws();
        match *self.b.get(self.i)? {
            b'{' => self.object(),
            b'[' => self.array(),
            b'"' => self.string().map(Json::Str),
            b't' => {
                self.literal("true")?;
                Some(Json::Bool(true))
            }
            b'f' => {
                self.literal("false")?;
                Some(Json::Bool(false))
            }
            b'n' => {
                self.literal("null")?;
                Some(Json::Null)
            }
            b'-' | b'0'..=b'9' => self.number(),
            _ => None,
        }
    }
    fn literal(&mut self, s: &str) -> Option<()> {
        if self.b.get(self.i..self.i + s.len())? == s.as_bytes() {
            self.i += s.len();
            Some(())
        } else {
            None
        }
    }
    fn object(&mut self) -> Option<Json> {
        self.i += 1;
        let mut out = Vec::new();
        self.ws();
        if self.b.get(self.i) == Some(&b'}') {
            self.i += 1;
            return Some(Json::Obj(out));
        }
        loop {
            self.ws();
            let key = self.string()?;
            self.ws();
            if self.b.get(self.i) != Some(&b':') {
                return None;
            }
            self.i += 1;
            let value = self.value()?;
            out.push((key, value));
            self.ws();
            match self.b.get(self.i)? {
                b',' => self.i += 1,
                b'}' => {
                    self.i += 1;
                    return Some(Json::Obj(out));
                }
                _ => return None,
            }
        }
    }
    fn array(&mut self) -> Option<Json> {
        self.i += 1;
        let mut out = Vec::new();
        self.ws();
        if self.b.get(self.i) == Some(&b']') {
            self.i += 1;
            return Some(Json::Arr(out));
        }
        loop {
            out.push(self.value()?);
            self.ws();
            match self.b.get(self.i)? {
                b',' => self.i += 1,
                b']' => {
                    self.i += 1;
                    return Some(Json::Arr(out));
                }
                _ => return None,
            }
        }
    }
    fn string(&mut self) -> Option<String> {
        if self.b.get(self.i) != Some(&b'"') {
            return None;
        }
        self.i += 1;
        let mut out = String::new();
        while self.i < self.b.len() {
            let c = self.b[self.i];
            self.i += 1;
            match c {
                b'"' => return Some(out),
                b'\\' => {
                    let e = *self.b.get(self.i)?;
                    self.i += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hex = std::str::from_utf8(self.b.get(self.i..self.i + 4)?).ok()?;
                            let code = u32::from_str_radix(hex, 16).ok()?;
                            out.push(char::from_u32(code)?);
                            self.i += 4;
                        }
                        _ => return None,
                    }
                }
                _ => {
                    // UTF-8 input: copy the rest of the character bytes.
                    let start = self.i - 1;
                    let len = if c < 0x80 {
                        1
                    } else if c >> 5 == 0b110 {
                        2
                    } else if c >> 4 == 0b1110 {
                        3
                    } else {
                        4
                    };
                    self.i = start + len;
                    out.push_str(std::str::from_utf8(self.b.get(start..self.i)?).ok()?);
                }
            }
        }
        None
    }
    fn number(&mut self) -> Option<Json> {
        let start = self.i;
        while self.i < self.b.len()
            && matches!(
                self.b[self.i],
                b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9'
            )
        {
            self.i += 1;
        }
        let s = std::str::from_utf8(self.b.get(start..self.i)?).ok()?;
        s.parse::<f64>().ok().map(Json::Num)
    }
}
