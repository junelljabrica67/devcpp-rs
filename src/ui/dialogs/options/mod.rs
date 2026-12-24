//! Editor, compiler, environment and other Options dialogs.
//!
//! `options_window` owns the dialog lifecycle (OK / Cancel / reset); each
//! kind of dialog is drawn by a page function in [`compiler`] or
//! [`simple_pages`].

mod compiler;
mod simple_pages;

use crate::app::*;
use crate::highlight;
use crate::settings;
use crate::ui::dialogs::{dialog_window, Dialog, DialogSpec};
use crate::ui::editor_options::{editor_tab, environment_tab, TabState};
use crate::ui::helpers::*;
use eframe::egui;

/// Mutable state shared by the pages while the dialog is open.
pub(super) struct OptionsState {
    tab: usize,
    subtab: usize,
    dtab: usize,
    selection: usize,
    install: Option<String>,
    chose_tab: Option<usize>,
    reset_settings: bool,
    done: bool,
    cancel: bool,
}

fn dialog_title(kind: Options) -> &'static str {
    match kind {
        Options::Compiler => "Compiler Options",
        Options::Editor => "Editor Options",
        Options::Project => "Project Options",
        Options::Template => "New Project Template",
        Options::Shortcuts => "Configure Shortcuts",
        Options::Tools => "Configure Tools",
        Options::Package => "Package Manager",
        Options::PrintSetup => "Print Setup",
        Options::Environment => "Environment Options",
        Options::List => "Window List",
    }
}

/// Draws the page for `kind`.
fn show_page(ui: &mut egui::Ui, app: &mut App, kind: Options, st: &mut OptionsState) {
    match kind {
        Options::Compiler => compiler::compiler_page(ui, app, st),
        Options::Editor => simple_pages::editor_page(ui, app, st),
        Options::Project => simple_pages::project_page(ui, app),
        Options::Template => simple_pages::template_page(ui, st),
        Options::Shortcuts => simple_pages::shortcuts_page(ui, app),
        Options::Tools => simple_pages::tools_page(ui, app, st),
        Options::Package => simple_pages::package_page(ui, st),
        Options::PrintSetup => simple_pages::print_setup_page(ui, app),
        Options::Environment => simple_pages::environment_page(ui, app, st),
        Options::List => simple_pages::window_list_page(ui, app, st),
    }
}

/// OK / Cancel / Help row at the bottom of every options dialog.
fn button_row(ui: &mut egui::Ui, kind: Options, st: &mut OptionsState) {
    ui.add_space(8.0);
    if kind == Options::Editor || kind == Options::Environment {
        ui.separator();
    }
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add_enabled(false, egui::Button::new("? Help"));
            if kind == Options::List {
                if ui.button("Close").clicked() {
                    st.cancel = true;
                }
            } else {
                if ui.button("✖ Cancel").clicked() {
                    st.cancel = true;
                }
                if ui.button("✔ OK").clicked() {
                    st.done = true;
                }
            }
        });
    });
}

impl App {
    /// Draws the active Options dialog.
    pub(crate) fn options_window(&mut self, ctx: &egui::Context) {
        let Some(kind) = self.options else { return };
        let mut st = OptionsState {
            tab: self.options_tab,
            subtab: self.options_subtab,
            dtab: self.options_dir_tab,
            selection: self.dialog_selection,
            install: None,
            chose_tab: None,
            reset_settings: false,
            done: false,
            cancel: false,
        };
        // Taken once when the dialog opens, not on every frame.
        let backup = self
            .options_backup
            .take()
            .unwrap_or_else(|| self.settings.clone());
        let spec = options_dialog_spec(kind, dialog_title(kind));
        let (_, open) = dialog_window(ctx, self, &spec, |ui, app| {
            show_page(ui, app, kind, &mut st);
            button_row(ui, kind, &mut st);
        });
        if !open {
            st.cancel = true;
        }
        self.options_tab = st.tab;
        self.options_subtab = st.subtab;
        self.options_dir_tab = st.dtab;
        self.dialog_selection = st.selection;
        highlight::install_popup_font(ctx, &self.settings.theme_config.ac_font_family);
        self.finish_options(ctx, kind, st, backup.clone());
        if self.options.is_some() {
            self.options_backup = Some(backup);
        }
    }

    /// Handles reset / package install / tab choice / Cancel / OK.
    fn finish_options(
        &mut self,
        ctx: &egui::Context,
        kind: Options,
        st: OptionsState,
        backup: settings::Settings,
    ) {
        if st.reset_settings {
            self.reset_all_settings(ctx);
            return;
        }
        if let Some(package) = st.install {
            match install_package(&package) {
                Ok(()) => self.notice = Some(format!("Started installing {package}.")),
                Err(e) => self.notice = Some(e),
            }
        }
        if let Some(i) = st.chose_tab {
            if i < self.tabs.len() {
                self.activate(i);
            }
            self.options = None;
            return;
        }
        if st.cancel {
            self.revert_options(ctx, backup);
        } else if st.done {
            self.commit_options(ctx, kind, st.tab);
        }
    }

    /// "Remove settings and exit": wipes the settings file and quits.
    fn reset_all_settings(&mut self, ctx: &egui::Context) {
        let _ = settings::Settings::remove_file();
        let mut fresh = settings::Settings::defaults();
        fresh
            .compiler_sets
            .push(settings::CompilerSet::new("System GCC"));
        self.settings = fresh;
        self.options = None;
        // Original "Remove settings and exit" quits without saving again.
        self.force_quit = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    /// Restores the settings from before the dialog opened.
    fn revert_options(&mut self, ctx: &egui::Context, backup: settings::Settings) {
        let positions = self.settings.dialog_positions.clone();
        self.settings = backup;
        self.settings.dialog_positions = positions;
        highlight::install_fonts(ctx, &self.settings.editor_font, &self.settings.gutter_font);
        highlight::install_popup_font(ctx, &self.settings.theme_config.ac_font_family);
        crate::widgets::color_picker::reset_color_pickers(ctx);
        let _ = self.settings.save();
        self.options = None;
    }

    /// Applies and saves the settings after OK.
    fn commit_options(&mut self, ctx: &egui::Context, kind: Options, template_choice: usize) {
        self.options = None;
        match kind {
            Options::Project => {
                if let Some(p) = &mut self.project {
                    for (key, value) in ["Compiler", "CppCompiler", "Linker"]
                        .iter()
                        .zip(&self.project_flags)
                    {
                        p.set_flags(key, value);
                    }
                }
                self.save_project();
            }
            Options::Template => self.new_project(template_choice),
            Options::Compiler
            | Options::Editor
            | Options::Environment
            | Options::PrintSetup
            | Options::Shortcuts
            | Options::Tools => {
                if let Err(e) = self.settings.save() {
                    self.notice = Some(format!("Cannot save the options: {e}"));
                }
                highlight::install_fonts(
                    ctx,
                    &self.settings.editor_font,
                    &self.settings.gutter_font,
                );
                self.apply_ui_style(ctx);
            }
            _ => {}
        }
        if matches!(kind, Options::Project | Options::Template) {
            let _ = self.settings.save();
        }
    }
}

/// Builds the dialog geometry for an options window kind.
fn options_dialog_spec(kind: Options, title: &str) -> DialogSpec<'_> {
    match kind {
        Options::Editor => DialogSpec::resizable("options", title, [880.0, 560.0], [900.0, 600.0]),
        Options::Environment => {
            DialogSpec::resizable("options", title, [620.0, 450.0], [680.0, 520.0])
        }
        _ => DialogSpec::fixed("options", title, [580.0, 300.0]),
    }
}

/// Options dialog wrapper implementing the shared dialog lifecycle.
pub struct OptionsDialog;

impl Dialog for OptionsDialog {
    /// Draws the requested options window.
    fn show(&mut self, ctx: &egui::Context, app: &mut App) {
        app.options_window(ctx);
    }
    /// Options are committed inside the window's OK handler.
    fn apply(&mut self, _app: &mut App) {}
    /// Closes the options dialog without applying further changes.
    fn cancel(&mut self, app: &mut App) {
        app.options = None;
    }
}
