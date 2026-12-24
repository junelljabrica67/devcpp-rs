//! Keyboard shortcut defaults, mapping and parsing.

use super::{Action, Key, Modifiers};

/// Returns the default keyboard shortcut bindings.
pub(crate) fn default_shortcuts() -> Vec<(String, String)> {
    [
        ("Replace in Files", "Ctrl+Shift+R"),
        ("Goto Function", "Ctrl+Shift+G"),
        ("Previous Tab", "Ctrl+Shift+Tab"),
        ("Find in Files", "Ctrl+Shift+F"),
        ("Format Current File", "Ctrl+Shift+A"),
        ("New Project", "Ctrl+Shift+N"),
        ("Save All", "Ctrl+Shift+S"),
        ("Next Tab", "Ctrl+Tab"),
        ("Replace", "Ctrl+R"),
        ("Print", "Ctrl+P"),
        ("Swap Header/Source", "Ctrl+Q"),
        ("Move To Other View", "Ctrl+M"),
        ("Incremental Search", "Ctrl+I"),
        ("Syntax Check Current File", "Ctrl+F9"),
        ("Full Screen", "Ctrl+F11"),
        ("Search Again Backwards", "Shift+F3"),
        ("Help", "F1"),
        ("Goto Breakpoint", "F2"),
        ("Toggle Breakpoint", "F4"),
        ("Debug / Continue", "F5"),
        ("Stop Execution", "F6"),
        ("Next Line", "F7"),
        ("Step Into", "F8"),
        ("Rebuild All", "F12"),
        ("Search Again", "F3"),
        ("Save", "Ctrl+S"),
        ("New Source File", "Ctrl+N"),
        ("Open", "Ctrl+O"),
        ("Close", "Ctrl+W"),
        ("Find", "Ctrl+F"),
        ("Goto Line", "Ctrl+G"),
        ("Compile", "F9"),
        ("Run", "F10"),
        ("Compile & Run", "F11"),
        ("Toggle Fold", "Ctrl+Shift+["),
        ("Fold All", "Ctrl+Shift+0"),
        ("Unfold All", "Ctrl+Shift+9"),
    ]
    .into_iter()
    .map(|(n, k)| (n.to_string(), k.to_string()))
    .collect()
}

/// Maps a configured shortcut name to its action.
pub(crate) fn action_for_shortcut(name: &str) -> Option<Action> {
    use Action::*;
    Some(match name {
        "Replace in Files" => ReplaceInFiles,
        "Goto Function" => GotoFunction,
        "Previous Tab" => PreviousTab,
        "Find in Files" => FindInFiles,
        "Format Current File" => Format,
        "New Project" => NewProject(0),
        "Save All" => SaveAll,
        "Next Tab" => NextTab,
        "Replace" => Replace,
        "Print" => Print,
        "Swap Header/Source" => SwapHeaderSource,
        "Move To Other View" => MoveToOtherView,
        "Incremental Search" => IncrementalSearch,
        "Syntax Check Current File" => SyntaxCheckCurrent,
        "Full Screen" => FullScreen,
        "Search Again Backwards" => SearchAgainBackwards,
        "Help" => Help,
        "Goto Breakpoint" => GotoBreakpoint,
        "Toggle Breakpoint" => ToggleBreakpoint,
        "Debug / Continue" => Debug,
        "Stop Execution" => Stop,
        "Next Line" => NextLine,
        "Step Into" => StepInto,
        "Rebuild All" => Rebuild,
        "Search Again" => FindNext,
        "Save" => Save,
        "New Source File" => New,
        "Open" => Open,
        "Close" => Close,
        "Find" => Find,
        "Goto Line" => GotoLine,
        "Compile" => Compile,
        "Run" => Run,
        "Compile & Run" => CompileRun,
        "Toggle Fold" => ToggleFold,
        "Fold All" => FoldAll,
        "Unfold All" => UnfoldAll,
        _ => return None,
    })
}

/// Parses a shortcut text such as Ctrl+F9 into modifiers and key.
pub(crate) fn parse_shortcut(text: &str) -> Option<(Modifiers, Key)> {
    let mut modifiers = Modifiers::NONE;
    let mut key = None;
    for part in text.split('+') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        match part.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => {
                modifiers.ctrl = true;
                modifiers.command = true;
            }
            "shift" => modifiers.shift = true,
            "alt" => modifiers.alt = true,
            _ => key = Key::from_name(part),
        }
    }
    key.map(|k| (modifiers, k))
}
