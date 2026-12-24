//! Core data types of the application: tabs, actions, prompts, popups and `App`.

use super::*;

/// Data structure for Tab.
pub(crate) struct Tab {
    pub(crate) id: u64,
    pub(crate) path: Option<PathBuf>,
    pub(crate) name: String,
    pub(crate) text: String,
    pub(crate) saved: String,
    pub(crate) cursor: (usize, usize),
    pub(crate) selected: usize,
    pub(crate) top_line: usize,
    pub(crate) left_char: usize,
    pub(crate) restore_cursor: bool,
    pub(crate) restore_scroll: bool,
    pub(crate) breakpoints: BTreeSet<usize>,
    /// Opening-brace source characters of collapsed code blocks.
    pub(crate) collapsed_folds: BTreeSet<usize>,
    /// Original TEditor.PreviousEditors: the chain of editors that were
    /// active when this tab was created, oldest first.
    pub(crate) previous_editors: Vec<u64>,
}

/// Enumeration for Action.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Action {
    New,
    Open,
    Save,
    SaveAs,
    SaveAll,
    Close,
    CloseAll,
    Exit,
    Undo,
    Redo,
    Cut,
    Copy,
    SelectAll,
    Find,
    FindNext,
    GotoLine,
    Compile,
    Run,
    CompileRun,
    SyntaxCheck,
    About,
    NewProject(usize),
    OpenProject,
    CloseProject,
    AddToProject,
    RemoveFromProject,
    ProjectOptions,
    Rebuild,
    Clean,
    Debug,
    Stop,
    NextLine,
    StepInto,
    StepOut,
    ToggleBreakpoint,
    Profile,
    ProfileAnalysis,
    DeleteProfile,
    Replace,
    FindInFiles,
    Format,
    Print,
    CompilerOptions,
    EditorOptions,
    ToggleProject,
    ToggleBottom,
    ToggleToolbar,
    NextTab,
    PreviousTab,
    ReplaceInFiles,
    SearchAgainBackwards,
    IncrementalSearch,
    GotoFunction,
    GotoBreakpoint,
    SyntaxCheckCurrent,
    Parameters,
    ViewMakefile,
    FullScreen,
    SwapHeaderSource,
    TodoList,
    ToggleStatusbar,
    ToggleToolbarGroup(usize),
    SelectTab(usize),
    OpenRecent(usize),
    ClearHistory,
    Properties,
    Help,
    TipOfDay,
    Donate,
    SaveProjectAs,
    NewProjectTemplate,
    NewClass,
    ImportMsvc,
    ExportMakefile,
    ExportHtml,
    PrintSetup,
    EnvironmentOptions,
    ConfigureShortcuts,
    ConfigureTools,
    RunTool(usize),
    ToggleFold,
    FoldAll,
    UnfoldAll,
    PackageManager,
    MoveToOtherView,
    ToggleFloatingProject,
    ToggleFloatingReport,
    WindowList,
}

/// Enumeration for Prompt.
#[derive(PartialEq, Clone, Copy)]
pub(crate) enum Prompt {
    Find,
    Goto,
    Replace,
    FindFiles,
    ReplaceFiles,
    Watch,
    Parameters,
    GotoFunction,
    ClassName,
}

/// What to continue with once an in-app confirmation has been answered.
#[derive(Clone)]
pub(crate) enum Resume {
    /// Close the editor tab with this id.
    CloseTab(u64),
    /// Close every editor tab.
    CloseAll,
    /// Close the current project.
    CloseProject,
    /// Open this project (asks whether to close the current one first).
    OpenProject(PathBuf),
    /// Open this project; the current one was already confirmed closed.
    OpenProjectConfirmed(PathBuf),
    /// Quit the application.
    Quit,
}

/// A Yes / No / Cancel question shown inside the application window.
pub(crate) struct Confirm {
    /// Question text.
    pub(crate) text: String,
    /// Whether a Cancel button is offered (otherwise only Yes / No).
    pub(crate) cancel: bool,
    /// What to continue with after Yes or No.
    pub(crate) resume: Resume,
}

/// Enumeration for Pane.
#[derive(PartialEq, Clone, Copy)]
pub(crate) enum Pane {
    Compiler,
    Log,
    Debug,
    Results,
}

/// Enumeration for Options.
#[derive(PartialEq, Clone, Copy)]
pub(crate) enum Options {
    Compiler,
    Editor,
    Project,
    Template,
    Shortcuts,
    Tools,
    Package,
    PrintSetup,
    Environment,
    List,
}

/// Data structure for CompletionPopup.
pub(crate) struct CompletionPopup {
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) prefix: String,
    pub(crate) context: ContextKind,
    pub(crate) candidates: Vec<Completion>,
    pub(crate) selected: usize,
    pub(crate) anchor: egui::Pos2,
}

/// Data structure for PendingCompletion.
pub(crate) struct PendingCompletion {
    pub(crate) due: std::time::Instant,
    pub(crate) tab_id: u64,
    pub(crate) at: usize,
    pub(crate) anchor: egui::Pos2,
}

/// Data structure for CompletionRequest.
pub(crate) struct CompletionRequest {
    pub(crate) cursor_at: usize,
    pub(crate) changed: bool,
    pub(crate) focused: bool,
    pub(crate) force: bool,
    pub(crate) anchor: egui::Pos2,
}

/// Data structure for Job.
pub(crate) struct Job {
    pub(crate) receive: Receiver<Outcome>,
    pub(crate) program: Option<PathBuf>,
    pub(crate) cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

/// Data structure for App.
pub(crate) struct App {
    pub(crate) tabs: Vec<Tab>,
    pub(crate) active: usize,
    pub(crate) next_id: u64,
    pub(crate) untitled: usize,
    pub(crate) icons: Vec<(u32, egui::TextureHandle)>,
    pub(crate) version: String,
    pub(crate) profile: usize,
    pub(crate) pane: Pane,
    pub(crate) project: Option<Project>,
    pub(crate) selected_unit: Option<usize>,

    pub(crate) debugger: Option<Debugger>,
    pub(crate) debug_line: Option<(PathBuf, usize)>,
    pub(crate) debug_start: bool,
    pub(crate) locals: Vec<(String, String)>,
    pub(crate) watches: Vec<(String, String)>,
    pub(crate) pending_watch: std::collections::VecDeque<usize>,
    pub(crate) debug_log: String,
    pub(crate) results: Vec<(PathBuf, usize, String)>,
    pub(crate) replacement: String,
    pub(crate) settings: Settings,
    pub(crate) options: Option<Options>,
    pub(crate) options_tab: usize,
    pub(crate) options_subtab: usize,
    pub(crate) options_dir_tab: usize,
    pub(crate) dialog_selection: usize,
    /// Settings from when the options dialog opened, for Cancel.
    pub(crate) options_backup: Option<crate::settings::Settings>,
    pub(crate) other_view: bool,
    pub(crate) other_tab: Option<usize>,
    pub(crate) floating_project: bool,
    pub(crate) floating_report: bool,
    pub(crate) project_flags: [String; 3],
    /// 0 = Project, 1 = Classes, 2 = Debug (original LeftActivePage).
    pub(crate) left_page: usize,
    pub(crate) hide_project: bool,
    pub(crate) hide_bottom: bool,
    pub(crate) hide_toolbar: bool,
    pub(crate) log: String,
    pub(crate) messages: Vec<Message>,
    pub(crate) job: Option<Job>,
    /// External program started by Run / Compile & Run.
    pub(crate) runner: Option<std::process::Child>,
    pub(crate) prompt: Option<Prompt>,
    pub(crate) input: String,
    pub(crate) find: String,
    pub(crate) goto: Option<(usize, usize, usize)>, // line, column, selection length
    pub(crate) completion: Option<CompletionPopup>,
    pub(crate) completion_suppress: Option<(usize, String)>,
    pub(crate) completion_due: Option<PendingCompletion>,
    pub(crate) incremental: bool,
    pub(crate) incremental_text: String,
    pub(crate) incremental_focus: bool,
    pub(crate) fullscreen: bool,
    pub(crate) events: Vec<egui::Event>,
    pub(crate) notice: Option<String>,
    /// Question currently waiting for the user's answer.
    pub(crate) confirm: Option<Confirm>,
    /// Answer given to `confirm`, consumed by the action that asked.
    pub(crate) pending_answer: Option<rfd::MessageDialogResult>,
    /// The user-level operation in progress, so a question can resume it.
    pub(crate) flow: Option<Resume>,
    pub(crate) quitting: bool,
    pub(crate) force_quit: bool,
    /// Window title last sent to the OS (it is only re-sent when it changes).
    pub(crate) window_title: String,
    pub(crate) last_autosave: std::time::Instant,
    pub(crate) progress_open: bool,
    pub(crate) progress_text: String,
}
