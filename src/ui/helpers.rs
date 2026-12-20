//! Small reusable egui helpers shared by menus, options tabs and dialogs.

use crate::app::*;
use crate::config::paths;
use crate::config::theme_io::{load_theme_from_disk, save_theme_to_disk};
use crate::settings;
use crate::widgets::color_picker::color_combo;
use eframe::egui;

/// Draws a menu item that sets the action when clicked.
pub(crate) fn menu_item(
    ui: &mut egui::Ui,
    out: &mut Option<Action>,
    label: &str,
    shortcut: &str,
    action: Action,
) {
    if ui
        .add(egui::Button::new(label).shortcut_text(shortcut))
        .clicked()
    {
        *out = Some(action);
        ui.close_menu();
    }
}

/// Draws a horizontal tab selector strip.
pub(crate) fn tab_strip(ui: &mut egui::Ui, labels: &[&str], current: &mut usize) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        for (i, label) in labels.iter().enumerate() {
            if ui.selectable_label(*current == i, *label).clicked() {
                *current = i;
            }
        }
    });
    ui.separator();
}

/// Draws a titled group box around content.
pub(crate) fn group_box<R>(
    ui: &mut egui::Ui,
    title: &str,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let width = ui.available_width();
    egui::Frame::group(ui.style())
        .inner_margin(egui::Margin::same(9.0))
        .show(ui, |ui| {
            ui.set_min_width((width - 22.0).max(80.0));
            ui.label(egui::RichText::new(title).strong());
            ui.add_space(1.0);
            add(ui)
        })
        .inner
}

/// Draws a scrollable font-family chooser.
pub(crate) fn font_choice_box(
    ui: &mut egui::Ui,
    id: &str,
    value: &mut String,
    width: f32,
    height: f32,
) {
    const FONTS: &[&str] = &[
        "Consolas",
        "Courier New",
        "DejaVu Sans Mono",
        "Liberation Mono",
        "Monospace",
        "Hack",
        "Inconsolata",
        "Fira Code",
        "Droid Sans Mono",
        "Ubuntu Mono",
    ];
    egui::Frame::none()
        .fill(ui.visuals().extreme_bg_color)
        .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
        .inner_margin(3.0)
        .show(ui, |ui| {
            ui.set_min_width(width);
            ui.set_max_width(width);
            egui::ScrollArea::vertical()
                .id_salt(id)
                .max_height(height)
                .min_scrolled_height(height)
                .show(ui, |ui| {
                    for font in FONTS {
                        let selected = value.eq_ignore_ascii_case(font);
                        if ui.selectable_label(selected, *font).clicked() {
                            *value = (*font).to_string();
                        }
                    }
                });
        });
}

/// Draws a directory/path row with a browse button.
pub(crate) fn dir_row(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut String,
    folder: bool,
    width: f32,
) {
    ui.label(label);
    ui.horizontal(|ui| {
        ui.add(egui::TextEdit::singleline(value).desired_width(width));
        if ui.button("...").on_hover_text("Browse").clicked() {
            let picked = if folder {
                rfd::FileDialog::new().pick_folder()
            } else {
                rfd::FileDialog::new().pick_file()
            };
            if let Some(p) = picked {
                *value = p.display().to_string();
            }
        }
    });
    ui.add_space(7.0);
}

// ---------------------------------------------------------------------------
// Editor Options tabs (General, Fonts, Colors, Snippets, Completion, Autosave)
// ---------------------------------------------------------------------------

/// Draws an editable list of directories with add/delete controls.
pub(crate) fn list_editor(ui: &mut egui::Ui, id: &str, text: &mut String) {
    let mut list = dir_list(text);
    let key = egui::Id::new(("dir-list", id));
    let mut selected = ui.data(|d| d.get_temp::<usize>(key).unwrap_or(0));
    selected = selected.min(list.len().saturating_sub(1));
    egui::Frame::none()
        .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
        .inner_margin(3.0)
        .show(ui, |ui| {
            egui::ScrollArea::both()
                .id_salt(("dir-scroll", id))
                .max_height(180.0)
                .min_scrolled_height(180.0)
                .show(ui, |ui| {
                    if list.is_empty() {
                        ui.weak("(no directories)");
                    }
                    for (i, item) in list.iter().enumerate() {
                        if ui.selectable_label(selected == i, item).clicked() {
                            selected = i;
                        }
                    }
                });
        });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if ui.button("Add...").clicked() {
            if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                list.push(dir.display().to_string());
                selected = list.len() - 1;
            }
        }
        if ui
            .add_enabled(selected < list.len(), egui::Button::new("Replace..."))
            .clicked()
        {
            if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                if selected < list.len() {
                    list[selected] = dir.display().to_string();
                }
            }
        }
        if ui
            .add_enabled(selected < list.len(), egui::Button::new("Delete"))
            .clicked()
            && selected < list.len()
        {
            list.remove(selected);
            selected = selected.min(list.len().saturating_sub(1));
        }
        if ui.button("Delete Invalid").clicked() {
            list.retain(|d| paths::is_dir(d));
            selected = selected.min(list.len().saturating_sub(1));
        }
    });
    write_dirs(text, &list);
    ui.data_mut(|d| d.insert_temp(key, selected));
}

/// Draws a labelled color swatch field row.
pub(crate) fn color_field_row(
    ui: &mut egui::Ui,
    label: &str,
    id: &str,
    field: &mut crate::model::Rgba,
    palette: &mut Vec<crate::model::Rgba>,
) {
    ui.label(label);
    color_combo(ui, id, field, palette);
    ui.end_row();
}

/// Draws save/load/reset theme file controls.
pub(crate) fn theme_actions(ui: &mut egui::Ui, s: &mut settings::Settings) {
    let status_id = egui::Id::new("devcpp-theme-status");
    let mut status = ui.data(|d| d.get_temp::<String>(status_id).unwrap_or_default());
    ui.horizontal(|ui| {
        if ui
            .button("Save theme as...")
            .on_hover_text("Write all theme settings to a JSON file")
            .clicked()
        {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Theme JSON", &["json"])
                .set_file_name("devcpp-theme.json")
                .save_file()
            {
                status = match save_theme_to_disk(&path, &s.theme_config) {
                    Ok(()) => format!("Saved theme to {}", path.display()),
                    Err(e) => format!("Could not save theme: {e}"),
                };
            }
        }
        if ui
            .button("Load theme")
            .on_hover_text("Load all theme settings from a JSON file")
            .clicked()
        {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Theme JSON", &["json"])
                .pick_file()
            {
                status = match load_theme_from_disk(&path) {
                    Ok(mut loaded) => {
                        loaded.normalize();
                        s.theme_config = loaded;
                        format!("Loaded theme from {}", path.display())
                    }
                    Err(e) => format!("Could not load theme: {e}"),
                };
            }
        }
        if ui
            .button("Reset to defaults")
            .on_hover_text("Restore the default dark theme")
            .clicked()
        {
            s.theme_config = settings::ThemeSettings::default_dark();
            status = "Reset to the default dark theme.".to_string();
        }
    });
    if !status.is_empty() {
        ui.weak(&status);
    }
    ui.ctx().data_mut(|d| d.insert_temp(status_id, status));
}
