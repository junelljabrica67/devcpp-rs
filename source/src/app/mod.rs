//! Application state, constructors and the eframe run loop.

/// Module actions.
pub(crate) mod actions;
/// Compiles the given build description and returns an outcome.
pub(crate) mod build;
/// Module completion.
pub(crate) mod completion;
/// Module debug.
pub(crate) mod debug;
#[cfg(test)]
mod feature_tests;
/// Module project.
pub(crate) mod project;
/// Module run loop.
pub(crate) mod run_loop;
/// Module shortcuts.
pub(crate) mod shortcuts;
#[cfg(test)]
mod tests;
mod text_helpers;
/// Module tools.
pub(crate) mod tools;
mod types;
/// Module util.
pub(crate) mod util;
/// Module verbose logging.
pub(crate) mod verbose;
/// Module workspace.
pub(crate) mod workspace;

use crate::compiler::{self, Build, Kind, Message, Outcome, Severity};
use crate::completion::{Completion, ContextKind, IncludeDelim, Kind as CompletionKind};
use crate::debugger::{Debugger, Event};
use crate::editops;
use crate::highlight::{self};
use crate::model::*;
use crate::project::Project;
use eframe::egui::{self, Color32, Key, Modifiers};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;

macro_rules! icons {
    ($($n:literal)*) => { [$(($n, include_bytes!(concat!("../../icons/", $n, ".png")).as_slice())),*] };
}

pub(crate) use shortcuts::{action_for_shortcut, default_shortcuts, parse_shortcut};
pub(crate) use text_helpers::*;
pub(crate) use types::*;
pub(crate) use util::*;

impl App {
    /// Creates a new value with default fields.
    pub(crate) fn new(ctx: &egui::Context, files: Vec<PathBuf>) -> Self {
        Self::new_with_settings(ctx, files, Settings::load())
    }

    /// Constructs the app with explicit settings (also used by tests).
    pub(crate) fn new_with_settings(
        ctx: &egui::Context,
        files: Vec<PathBuf>,
        settings: Settings,
    ) -> Self {
        highlight::install_fonts(ctx, &settings.editor_font, &settings.gutter_font);
        highlight::install_popup_font(ctx, &settings.theme_config.ac_font_family);
        ctx.set_visuals(egui::Visuals::light());
        let icons = icons!(1 4 6 8 9 10 11 13 14 21 22 24 25 26 27 28 30 31 32 33 43 44 47 50)
            .map(|(n, data)| (n, load_icon(ctx, n, data)))
            .into();
        let left_page = settings.left_active_page.min(2);
        let floating_project = settings.project_float;
        let floating_report = settings.message_float;
        let hide_project = !settings.show_left_pages;
        let mut app = App {
            tabs: Vec::new(),
            active: 0,
            next_id: 0,
            untitled: 0,
            icons,
            version: compiler::version(),
            profile: 0,
            pane: Pane::Compiler,
            project: None,
            selected_unit: None,
            debugger: None,
            debug_line: None,
            debug_start: false,
            locals: Vec::new(),
            watches: Vec::new(),
            pending_watch: Default::default(),
            debug_log: String::new(),
            results: Vec::new(),
            replacement: String::new(),
            settings,
            options: None,
            options_tab: 0,
            options_subtab: 0,
            options_dir_tab: 0,
            dialog_selection: 0,
            options_backup: None,
            other_view: false,
            other_tab: None,
            floating_project,
            floating_report,
            project_flags: Default::default(),
            left_page,
            hide_project,
            hide_bottom: false,
            hide_toolbar: false,
            log: String::new(),
            messages: Vec::new(),
            job: None,
            runner: None,
            prompt: None,
            input: String::new(),
            find: String::new(),
            goto: None,
            completion: None,
            completion_suppress: None,
            completion_due: None,
            incremental: false,
            incremental_text: String::new(),
            incremental_focus: false,
            fullscreen: false,
            events: Vec::new(),
            notice: None,
            confirm: None,
            pending_answer: None,
            flow: None,
            quitting: false,
            force_quit: false,
            window_title: String::new(),
            last_autosave: std::time::Instant::now(),
            progress_open: false,
            progress_text: String::new(),
        };
        app.apply_ui_style(ctx);
        for f in files {
            app.open(f);
        }
        if app.tabs.is_empty() {
            app.new_tab();
        }
        app
    }

    /// Implements icon.
    pub(crate) fn icon(&self, n: u32) -> egui::Image<'static> {
        let tex = &self
            .icons
            .iter()
            .find(|(i, _)| *i == n)
            .expect("bundled icon")
            .1;
        egui::Image::new((tex.id(), egui::vec2(16.0, 16.0)))
    }

    /// Implements apply ui style.
    pub(crate) fn apply_ui_style(&self, ctx: &egui::Context) {
        let dark = self.settings.theme == "Dark";
        ctx.set_visuals(if dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        });
        let scale = self.settings.ui_font_size.clamp(6, 24) as f32 / 9.0;
        let (body, small, heading) = (14.0 * scale, 10.0 * scale, 20.0 * scale);
        ctx.style_mut(|style| {
            style.text_styles.insert(
                egui::TextStyle::Body,
                egui::FontId::new(body, egui::FontFamily::Proportional),
            );
            style.text_styles.insert(
                egui::TextStyle::Button,
                egui::FontId::new(body, egui::FontFamily::Proportional),
            );
            style.text_styles.insert(
                egui::TextStyle::Small,
                egui::FontId::new(small, egui::FontFamily::Proportional),
            );
            style.text_styles.insert(
                egui::TextStyle::Heading,
                egui::FontId::new(heading, egui::FontFamily::Proportional),
            );
            style.text_styles.insert(
                egui::TextStyle::Monospace,
                egui::FontId::new(10.0 * scale, egui::FontFamily::Monospace),
            );
        });
    }
}
