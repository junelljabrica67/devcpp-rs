//! Shared pure helpers for compiler flags, directories and packages.

use eframe::egui;

/// Splits a whitespace-separated option string into words.
pub(crate) fn words(s: &str) -> Vec<String> {
    s.split_whitespace().map(String::from).collect()
}

/// Splits a compiler directory string into non-empty paths.
pub(crate) fn dirs(s: &str) -> Vec<String> {
    s.lines()
        .flat_map(|l| l.split(';'))
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(String::from)
        .collect()
}

/// Returns a trimmed tool name or a fallback when empty.
pub(crate) fn tool(s: &str, default: &str) -> String {
    if s.trim().is_empty() {
        default.into()
    } else {
        s.trim().into()
    }
}

/// Returns true when the given compiler flag is present.
pub(crate) fn has_flag(flags: &str, flag: &str) -> bool {
    words(flags).iter().any(|w| w == flag)
}

/// Adds or removes a flag from a compiler flag string.
pub(crate) fn toggle_flag(flags: &mut String, flag: &str, on: bool) {
    let mut v = words(flags);
    let present = v.iter().any(|w| w == flag);
    if on && !present {
        v.push(flag.into());
    } else if !on && present {
        v.retain(|w| w != flag);
    }
    *flags = v.join(" ");
}

/// Returns the optimization level flag in a flag string.
pub(crate) fn opt_level(flags: &str) -> String {
    words(flags)
        .into_iter()
        .find(|w| w.starts_with("-O") || w == "-Os" || w == "-Ofast")
        .unwrap_or_default()
}

/// Replaces the optimization level flag in a flag string.
pub(crate) fn set_opt_level(flags: &mut String, level: &str) {
    let mut v = words(flags);
    v.retain(|w| !(w.starts_with("-O") || w == "-Os" || w == "-Ofast"));
    if !level.is_empty() {
        v.push(level.into());
    }
    *flags = v.join(" ");
}

/// Draws a Yes/No flag grid row and updates the flag string.
pub(crate) fn yes_no_flag(ui: &mut egui::Ui, label: &str, flags: &mut String, flag: &str) {
    ui.label(label);
    let old = has_flag(flags, flag);
    let mut on = old;
    egui::ComboBox::from_id_salt(("flag", label))
        .selected_text(if on { "Yes" } else { "No" })
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut on, true, "Yes");
            ui.selectable_value(&mut on, false, "No");
        });
    if on != old {
        toggle_flag(flags, flag, on);
    }
    ui.end_row();
}

/// Splits stored directory settings into a list.
pub(crate) fn dir_list(text: &str) -> Vec<String> {
    dirs(text)
}

/// Joins directory list entries back into stored text.
pub(crate) fn write_dirs(text: &mut String, list: &[String]) {
    *text = list.join("\n");
}

/// Escapes HTML-special characters in text.
pub(crate) fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Checks whether a development package is installed.
pub(crate) fn package_installed(name: &str) -> bool {
    for (manager, args) in [("pacman", "-Q"), ("dpkg", "-s"), ("rpm", "-q")] {
        if let Ok(out) = std::process::Command::new(manager)
            .args([args, name])
            .output()
        {
            if out.status.success() {
                return true;
            }
        }
    }
    false
}

/// Starts installing a development package with the system package manager.
pub(crate) fn install_package(name: &str) -> Result<(), String> {
    let has = |p: &str| {
        std::process::Command::new("which")
            .arg(p)
            .output()
            .is_ok_and(|o| o.status.success())
    };
    let (program, args): (&str, Vec<String>) = if has("pacman") {
        (
            "pkexec",
            vec!["pacman".into(), "-S".into(), "--needed".into(), name.into()],
        )
    } else if has("apt-get") {
        (
            "pkexec",
            vec!["apt-get".into(), "install".into(), "-y".into(), name.into()],
        )
    } else {
        return Err("No supported package manager was found (pacman/apt-get).".into());
    };
    if !has("pkexec") {
        return Err(format!(
            "Install it with your package manager: sudo pacman -S --needed {name}"
        ));
    }
    std::process::Command::new(program)
        .args(args)
        .spawn()
        .map(|mut c| {
            std::thread::spawn(move || c.wait());
        })
        .map_err(|e| format!("Cannot start package manager: {e}"))
}
