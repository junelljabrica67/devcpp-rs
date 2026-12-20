//! Minimal INI reading/writing that keeps unknown sections and keys.

use std::path::Path;

pub(super) type IniSections = Vec<(String, Vec<(String, String)>)>;

pub(super) fn parse_ini_text(text: &str) -> IniSections {
    let mut sections: IniSections = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            sections.push((name.to_string(), Vec::new()));
        } else if let (Some((k, v)), Some(s)) = (line.split_once('='), sections.last_mut()) {
            s.1.push((k.to_string(), v.to_string()));
        }
    }
    sections
}

pub(super) fn ini_get<'a>(sections: &'a IniSections, section: &str, key: &str) -> Option<&'a str> {
    let s = sections
        .iter()
        .find(|s| s.0.eq_ignore_ascii_case(section))?;
    s.1.iter()
        .find(|kv| kv.0.eq_ignore_ascii_case(key))
        .map(|kv| kv.1.as_str())
}

pub(super) fn ini_set(sections: &mut IniSections, section: &str, key: &str, value: &str) {
    let i = match sections
        .iter()
        .position(|s| s.0.eq_ignore_ascii_case(section))
    {
        Some(i) => i,
        None => {
            sections.push((section.to_string(), Vec::new()));
            sections.len() - 1
        }
    };
    let entries = &mut sections[i].1;
    match entries.iter_mut().find(|kv| kv.0.eq_ignore_ascii_case(key)) {
        Some(kv) => kv.1 = value.to_string(),
        None => entries.push((key.to_string(), value.to_string())),
    }
}

pub(super) fn write_ini(path: &Path, sections: &IniSections) -> Result<(), String> {
    let mut text = String::new();
    for (name, entries) in sections {
        text.push_str(&format!("[{name}]\r\n"));
        for (k, v) in entries {
            text.push_str(&format!("{k}={v}\r\n"));
        }
    }
    std::fs::write(path, text).map_err(|e| e.to_string())
}

pub(super) fn is_unit_section(name: &str) -> bool {
    let Some(rest) = name.strip_prefix("Unit") else {
        return false;
    };
    !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit())
}
