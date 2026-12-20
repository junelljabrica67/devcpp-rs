//! Editor Options tabs and their shared trait/state.

/// Module autocomplete.
pub(crate) mod autocomplete;
/// Module autosave.
pub(crate) mod autosave;
/// Module colors.
pub(crate) mod colors;
/// Module completion.
pub(crate) mod completion;
/// Module environment.
pub(crate) mod environment;
/// Module fonts.
pub(crate) mod fonts;
/// Module general.
pub(crate) mod general;
/// Module previews.
pub(crate) mod previews;
/// Module snippets.
pub(crate) mod snippets;
/// Module tabs.
pub(crate) mod tabs;

use crate::settings;
use eframe::egui;

/// Mutable per-dialog state shared by options tabs (sub-tab and list selection).
#[derive(Default)]
pub struct TabState {
    /// Selected sub-tab within Snippets or Completion.
    pub subtab: usize,
    /// Selected row in the Colors list or other list editors.
    pub selection: usize,
}

/// One tab page in the Editor/Environment Options dialog.
pub trait SettingsTab {
    /// Human-readable tab title shown in the tab strip.
    fn title(&self) -> &'static str;
    /// Draws the tab page.
    fn show(&self, ui: &mut egui::Ui, settings: &mut settings::Settings, state: &mut TabState);
}

/// Returns the Editor Options tab implementation for a tab index.
pub fn editor_tab(index: usize) -> &'static dyn SettingsTab {
    use crate::ui::editor_options::*;
    match index {
        0 => &general::GeneralTab,
        1 => &fonts::FontsTab,
        2 => &colors::ColorsTab,
        3 => &snippets::SnippetsTab,
        4 => &completion::CompletionTab,
        5 => &autocomplete::AutocompleteTab,
        6 => &tabs::TabsTab,
        _ => &autosave::AutosaveTab,
    }
}

/// Returns the Environment Options tab implementation for a tab index.
pub fn environment_tab(index: usize) -> &'static dyn SettingsTab {
    use crate::ui::editor_options::environment::*;
    match index {
        0 => &EnvGeneralTab,
        1 => &EnvDirectoriesTab,
        2 => &EnvProgramsTab,
        _ => &EnvAssociationsTab,
    }
}
