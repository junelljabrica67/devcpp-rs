//! Environment Options tabs: general, directories, external programs and associations.

use crate::model::*;
use crate::settings;
use crate::ui::helpers::*;
use eframe::egui;

/// Draws the Environment General tab.
pub(crate) fn env_general_tab(ui: &mut egui::Ui, s: &mut settings::Settings) {
    ui.columns(2, |cols| {
        cols[0].checkbox(&mut s.default_cpp_project, "Default to C++ on new project");
        cols[0].checkbox(&mut s.create_backups, "Create backups when opening files");
        cols[0].checkbox(&mut s.minimize_on_run, "Minimize on run");
        cols[0].checkbox(&mut s.toolbars_fullscreen, "Show toolbars in full screen");
        cols[0].checkbox(&mut s.multiline_tabs, "Enable multiline tabs in editor");
        cols[0].checkbox(
            &mut s.pause_after_run,
            "Pause console programs after return",
        );
        cols[0].checkbox(
            &mut s.check_associations,
            "Check file associations on startup",
        );

        cols[1].label("Recent file list length:");
        cols[1].add_sized(
            [90.0, 20.0],
            egui::DragValue::new(&mut s.recent_limit).range(1..=50),
        );
        cols[1].add_space(4.0);
        cols[1].label("Editor tab location:");
        egui::ComboBox::from_id_salt("tab-location")
            .selected_text(&s.tab_location)
            .width(170.0)
            .show_ui(&mut cols[1], |ui| {
                for name in ["Top", "Bottom"] {
                    ui.selectable_value(&mut s.tab_location, name.into(), name);
                }
            });
        cols[1].add_space(4.0);
        cols[1].label("Language:");
        egui::ComboBox::from_id_salt("language")
            .selected_text(&s.language)
            .width(170.0)
            .show_ui(&mut cols[1], |ui| {
                for name in ["English (Original)", "English (United States)"] {
                    ui.selectable_value(&mut s.language, name.into(), name);
                }
            });
        cols[1].add_space(4.0);
        cols[1].label("Theme:");
        egui::ComboBox::from_id_salt("ui-theme")
            .selected_text(&s.theme)
            .width(170.0)
            .show_ui(&mut cols[1], |ui| {
                for name in ["New Look", "Classic", "Dark"] {
                    ui.selectable_value(&mut s.theme, name.into(), name);
                }
            });
        cols[1].add_space(4.0);
        cols[1].horizontal(|ui| {
            ui.label("UI font:");
            egui::ComboBox::from_id_salt("ui-font")
                .selected_text(&s.ui_font)
                .width(110.0)
                .show_ui(ui, |ui| {
                    for name in ["Arial", "Sans Serif", "Monospace", "Ubuntu"] {
                        ui.selectable_value(&mut s.ui_font, name.into(), name);
                    }
                });
            ui.add(egui::DragValue::new(&mut s.ui_font_size).range(6..=24));
        });
    });
    ui.add_space(8.0);
    ui.columns(2, |cols| {
        cols[0].vertical(|ui| {
            group_box(ui, "Debug Variables Browser", |ui| {
                ui.checkbox(&mut s.watch_under_mouse, "Watch variable under mouse");
            });
            ui.add_space(4.0);
            group_box(ui, "Compilation Progress Window", |ui| {
                ui.checkbox(&mut s.show_progress, "Show during compilation");
                ui.checkbox(&mut s.auto_close_progress, "Auto close after compilation");
            });
        });
        cols[1].vertical(|ui| {
            group_box(ui, "Project Auto Open", |ui| {
                ui.radio_value(&mut s.project_auto_open, 0, "All files");
                ui.radio_value(&mut s.project_auto_open, 1, "Only first file");
                ui.radio_value(
                    &mut s.project_auto_open,
                    2,
                    "Opened files at previous close",
                );
                ui.radio_value(&mut s.project_auto_open, 3, "None");
            });
        });
    });
}

/// Draws the Environment Directories tab.
pub(crate) fn env_directories_tab(ui: &mut egui::Ui, s: &mut settings::Settings) -> bool {
    let mut reset = false;
    ui.label("Current options directory. Click the button to reset Dev-C++.");
    ui.horizontal(|ui| {
        ui.add(egui::TextEdit::singleline(&mut s.options_dir).desired_width(280.0));
        if ui.button("Remove settings and exit").clicked() {
            reset = true;
        }
    });
    ui.add_space(10.0);
    dir_row(
        ui,
        "User's default directory:",
        &mut s.user_dir,
        true,
        310.0,
    );
    dir_row(
        ui,
        "Templates directory:",
        &mut s.templates_dir,
        true,
        310.0,
    );
    dir_row(ui, "Icon library path:", &mut s.icons_dir, true, 310.0);
    dir_row(ui, "Language files path:", &mut s.lang_dir, true, 310.0);
    dir_row(
        ui,
        "Splash screen image:",
        &mut s.splash_image,
        false,
        310.0,
    );
    reset
}

/// Draws the Environment External Programs tab.
pub(crate) fn env_programs_tab(
    ui: &mut egui::Ui,
    s: &mut settings::Settings,
    selection: &mut usize,
) {
    ui.label("External program associations:");
    ui.add_space(4.0);
    let mut add = false;
    let mut delete = false;
    egui::Frame::none()
        .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
        .inner_margin(2.0)
        .show(ui, |ui| {
            ui.set_min_width(460.0);
            ui.set_min_height(300.0);
            egui::ScrollArea::vertical()
                .id_salt("external-programs")
                .max_height(300.0)
                .min_scrolled_height(300.0)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.add_space(4.0);
                        ui.add_sized(
                            egui::vec2(80.0, 18.0),
                            egui::Label::new(egui::RichText::new("Extension").strong()),
                        );
                        ui.add_space(30.0);
                        ui.label(egui::RichText::new("External program").strong());
                    });
                    ui.separator();
                    if s.external_programs.is_empty() {
                        ui.add_space(16.0);
                        ui.weak("Click Add to associate an extension with a program.");
                    }
                    *selection = (*selection).min(s.external_programs.len().saturating_sub(1));
                    for (i, (ext, program)) in s.external_programs.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            if ui.selectable_label(*selection == i, " ").clicked() {
                                *selection = i;
                            }
                            ui.add(
                                egui::TextEdit::singleline(ext)
                                    .desired_width(75.0)
                                    .hint_text("ext"),
                            );
                            ui.add_space(22.0);
                            ui.add(
                                egui::TextEdit::singleline(program)
                                    .desired_width(250.0)
                                    .hint_text("program"),
                            );
                        });
                    }
                });
        });
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        let w = ui.available_width();
        ui.add_space((w - 190.0).max(0.0) / 2.0);
        if ui
            .add(egui::Button::new("Add").min_size(egui::vec2(85.0, 22.0)))
            .clicked()
        {
            add = true;
        }
        if ui
            .add_enabled(
                !s.external_programs.is_empty(),
                egui::Button::new("Delete").min_size(egui::vec2(85.0, 22.0)),
            )
            .clicked()
        {
            delete = true;
        }
    });
    if add {
        s.external_programs.push((String::new(), String::new()));
        *selection = s.external_programs.len() - 1;
    } else if delete && !s.external_programs.is_empty() {
        let idx = (*selection).min(s.external_programs.len() - 1);
        s.external_programs.remove(idx);
        *selection = idx.min(s.external_programs.len().saturating_sub(1));
    }
}

/// Draws the Environment File Associations tab.
pub(crate) fn env_associations_tab(ui: &mut egui::Ui, s: &mut settings::Settings) {
    ui.label("File Types:");
    ui.add_space(4.0);
    egui::Frame::none()
        .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
        .inner_margin(8.0)
        .show(ui, |ui| {
            ui.set_min_width(480.0);
            ui.set_min_height(345.0);
            ui.add_space(4.0);
            if s.associations.len() != ASSOCIATIONS.len() {
                s.associations
                    .resize(ASSOCIATIONS.len(), (String::new(), false));
            }
            for (i, (_, label)) in ASSOCIATIONS.iter().enumerate() {
                if let Some((_, on)) = s.associations.get_mut(i) {
                    ui.checkbox(on, *label);
                }
            }
        });
    ui.add_space(8.0);
    ui.label("Just check or un-check for which file types Dev-C++ will be registered as the default application to open them...");
}

/// General tab of the Environment Options dialog.
pub(crate) struct EnvGeneralTab;

impl crate::ui::editor_options::SettingsTab for EnvGeneralTab {
    fn title(&self) -> &'static str {
        "General"
    }
    fn show(
        &self,
        ui: &mut egui::Ui,
        settings: &mut settings::Settings,
        _state: &mut crate::ui::editor_options::TabState,
    ) {
        env_general_tab(ui, settings);
    }
}

/// Directories tab of the Environment Options dialog.
pub(crate) struct EnvDirectoriesTab;

impl crate::ui::editor_options::SettingsTab for EnvDirectoriesTab {
    fn title(&self) -> &'static str {
        "Directories"
    }
    fn show(
        &self,
        ui: &mut egui::Ui,
        settings: &mut settings::Settings,
        _state: &mut crate::ui::editor_options::TabState,
    ) {
        env_directories_tab(ui, settings);
    }
}

/// External Programs tab of the Environment Options dialog.
pub(crate) struct EnvProgramsTab;

impl crate::ui::editor_options::SettingsTab for EnvProgramsTab {
    fn title(&self) -> &'static str {
        "External Programs"
    }
    fn show(
        &self,
        ui: &mut egui::Ui,
        settings: &mut settings::Settings,
        state: &mut crate::ui::editor_options::TabState,
    ) {
        env_programs_tab(ui, settings, &mut state.selection);
    }
}

/// File Associations tab of the Environment Options dialog.
pub(crate) struct EnvAssociationsTab;

impl crate::ui::editor_options::SettingsTab for EnvAssociationsTab {
    fn title(&self) -> &'static str {
        "File Associations"
    }
    fn show(
        &self,
        ui: &mut egui::Ui,
        settings: &mut settings::Settings,
        _state: &mut crate::ui::editor_options::TabState,
    ) {
        env_associations_tab(ui, settings);
    }
}
