//! Feature regression tests moved from the former features module.

use super::*;
use crate::completion;
use crate::model::*;
use crate::settings;
use crate::ui::editor_options::previews::accept_hint;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("devcpp-features-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn make_app(auto_open: usize) -> App {
    let mut settings = Settings::defaults();
    settings.project_auto_open = auto_open;
    App::new_with_settings(&egui::Context::default(), Vec::new(), settings)
}

#[test]
fn project_layout_is_applied_to_units_already_open() {
    let dir = temp_dir("layout-open");
    let a = dir.join("a.cpp");
    std::fs::write(&a, "1\n2\n3\n4\n5\n").unwrap();
    let dev = dir.join("p.dev");
    std::fs::write(
        &dev,
        "[Project]\nName=p\nUnitCount=1\n[Unit1]\nFileName=a.cpp\n",
    )
    .unwrap();
    std::fs::write(dir.join("p.layout"),
            "[Editors]\nOrder=0\nFocused=0\n[Editor_0]\nCursorRow=4\nCursorCol=2\nTopLine=3\nLeftChar=2\n").unwrap();
    let mut app = make_app(2);
    // Open the file on its own first, like a user who already had it open.
    app.open(a.clone());
    assert_eq!(app.tabs[0].cursor, (1, 1));
    app.open_project(dev);
    let tab = app
        .tabs
        .iter()
        .find(|t| t.path.as_deref() == Some(a.as_path()))
        .unwrap();
    assert_eq!((tab.cursor, tab.top_line, tab.left_char), ((4, 2), 3, 2));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn stop_activity_terminates_a_running_program() {
    let mut app = make_app(0);
    let child = std::process::Command::new("sleep")
        .arg("30")
        .spawn()
        .unwrap();
    app.runner = Some(child);
    app.stop_activity();
    assert!(app.runner.is_none());
    // give the reaper a moment if needed; kill_tree already waited
    assert!(app.job.is_none());
    assert!(app.debugger.is_none());
}

#[test]
fn project_open_restores_layout_order_focus_and_cursors() {
    let dir = temp_dir("layout");
    let a = dir.join("a.cpp");
    let b = dir.join("b.cpp");
    std::fs::write(&a, "1\n2\n3\n4\n5\n").unwrap();
    std::fs::write(&b, "1\n2\n3\n4\n5\n6\n").unwrap();
    let dev = dir.join("p.dev");
    std::fs::write(
        &dev,
        "[Project]\nName=p\nUnitCount=2\n[Unit1]\nFileName=a.cpp\n[Unit2]\nFileName=b.cpp\n",
    )
    .unwrap();
    std::fs::write(dir.join("p.layout"),
            "[Editors]\nOrder=1,0\nFocused=1\n[Editor_0]\nCursorRow=3\nCursorCol=4\nTopLine=2\nLeftChar=1\n[Editor_1]\nCursorRow=5\nCursorCol=2\nTopLine=4\nLeftChar=3\n").unwrap();

    let mut app = make_app(2);
    app.open_project(dev.clone());
    assert_eq!(app.project.as_ref().unwrap().path, dev);
    let tab_a = app
        .tabs
        .iter()
        .find(|t| t.path.as_deref() == Some(a.as_path()))
        .unwrap();
    assert_eq!(tab_a.cursor, (3, 4));
    assert_eq!(tab_a.top_line, 2);
    assert_eq!(tab_a.left_char, 1);
    let tab_b = app
        .tabs
        .iter()
        .find(|t| t.path.as_deref() == Some(b.as_path()))
        .unwrap();
    assert_eq!(tab_b.cursor, (5, 2));
    assert_eq!(tab_b.top_line, 4);
    assert_eq!(tab_b.left_char, 3);
    let pos_a = app
        .tabs
        .iter()
        .position(|t| t.path.as_deref() == Some(a.as_path()))
        .unwrap();
    let pos_b = app
        .tabs
        .iter()
        .position(|t| t.path.as_deref() == Some(b.as_path()))
        .unwrap();
    assert!(pos_b < pos_a, "Order=1,0 must open b before a");
    // Focused=1 selects unit index 1 (b.cpp), which was opened second.
    assert_eq!(app.tabs[app.active].path.as_deref(), Some(b.as_path()));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn closing_modified_project_honors_cancel_no_and_yes() {
    let dir = temp_dir("close-project");
    let a = dir.join("a.cpp");
    std::fs::write(&a, "int main() { return 0; }\n").unwrap();
    let dev = dir.join("p.dev");
    std::fs::write(
        &dev,
        "[Project]\nName=p\nUnitCount=1\n[Unit1]\nFileName=a.cpp\n",
    )
    .unwrap();
    let modified = "int main() { return 0; }\n// changed\n";

    // Cancel keeps the project, unit editor and modification state.
    let mut app = make_app(0);
    app.open_project(dev.clone());
    app.tabs
        .iter_mut()
        .find(|t| t.path.as_deref() == Some(a.as_path()))
        .unwrap()
        .text = modified.into();
    assert!(app.project_modified());
    let name_seen = std::cell::RefCell::new(String::new());
    let ok = app.close_project_with(|name| {
        *name_seen.borrow_mut() = name.to_string();
        rfd::MessageDialogResult::Cancel
    });
    assert!(!ok);
    assert_eq!(&*name_seen.borrow(), "p");
    assert!(app.project.is_some());
    assert!(app.project_modified());
    assert!(app
        .tabs
        .iter()
        .any(|t| t.path.as_deref() == Some(a.as_path())));
    assert_eq!(
        std::fs::read_to_string(&a).unwrap(),
        "int main() { return 0; }\n"
    );

    // No closes without saving the unit, saves the layout and adds the
    // project to the MRU history.
    let mut app = make_app(0);
    app.open_project(dev.clone());
    app.tabs
        .iter_mut()
        .find(|t| t.path.as_deref() == Some(a.as_path()))
        .unwrap()
        .text = modified.into();
    let ok = app.close_project_with(|_| rfd::MessageDialogResult::No);
    assert!(ok);
    assert!(app.project.is_none());
    assert!(!app
        .tabs
        .iter()
        .any(|t| t.path.as_deref() == Some(a.as_path())));
    assert_eq!(
        std::fs::read_to_string(&a).unwrap(),
        "int main() { return 0; }\n"
    );
    let layout = std::fs::read_to_string(dir.join("p.layout")).unwrap();
    assert!(layout.contains("Order=0"));
    assert_eq!(
        app.settings.recent.first().map(String::as_str),
        Some(dev.to_string_lossy().as_ref())
    );

    // Yes saves the modified unit and closes the project.
    let mut app = make_app(0);
    app.open_project(dev.clone());
    app.tabs
        .iter_mut()
        .find(|t| t.path.as_deref() == Some(a.as_path()))
        .unwrap()
        .text = modified.into();
    let ok = app.close_project_with(|_| rfd::MessageDialogResult::Yes);
    assert!(ok);
    assert!(app.project.is_none());
    assert_eq!(std::fs::read_to_string(&a).unwrap(), modified);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn project_metadata_modification_also_prompts_and_can_discard() {
    let dir = temp_dir("project-meta");
    let a = dir.join("a.cpp");
    std::fs::write(&a, "int main() { return 0; }\n").unwrap();
    let dev = dir.join("p.dev");
    std::fs::write(
        &dev,
        "[Project]\nName=p\nUnitCount=1\n[Unit1]\nFileName=a.cpp\n",
    )
    .unwrap();
    let mut app = make_app(0);
    app.open_project(dev);
    app.project.as_mut().unwrap().set_flags("Linker", "-lm");
    assert!(app.project_modified());
    let ok = app.close_project_with(|_| rfd::MessageDialogResult::No);
    assert!(ok);
    assert!(app.project.is_none());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn shutdown_closes_project_first_and_aborts_on_cancel() {
    let dir = temp_dir("shutdown");
    let a = dir.join("a.cpp");
    std::fs::write(&a, "int main() { return 0; }\n").unwrap();
    let dev = dir.join("p.dev");
    std::fs::write(
        &dev,
        "[Project]\nName=p\nUnitCount=1\n[Unit1]\nFileName=a.cpp\n",
    )
    .unwrap();

    let mut app = make_app(0);
    app.open_project(dev.clone());
    app.tabs
        .iter_mut()
        .find(|t| t.path.as_deref() == Some(a.as_path()))
        .unwrap()
        .text = "changed".into();
    let mut order = Vec::new();
    let ok = app.shutdown_with(|s| {
        order.push("project");
        s.close_project_with(|_| rfd::MessageDialogResult::Cancel)
    });
    assert!(!ok);
    assert_eq!(order, ["project"]);
    assert!(app.project.is_some());
    assert!(app
        .tabs
        .iter()
        .any(|t| t.path.as_deref() == Some(a.as_path())));

    // Even if the close callback succeeds, an open project aborts shutdown
    // before any editor is closed.
    let before = app.tabs.len();
    let ok = app.shutdown_with(|_| true);
    assert!(!ok);
    assert_eq!(app.tabs.len(), before);

    // Closing the project and then all unmodified editors completes.
    let mut app = make_app(0);
    app.open_project(dev);
    let mut order = Vec::new();
    let ok = app.shutdown_with(|s| {
        order.push("project");
        s.close_project_with(|_| rfd::MessageDialogResult::No)
    });
    assert!(ok);
    assert_eq!(order, ["project"]);
    assert!(app.project.is_none());
    assert!(app.tabs.is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn picker_conversions_names_and_defaults() {
    for rgb in [
        [0, 0, 0],
        [255, 255, 255],
        [255, 0, 0],
        [0, 255, 0],
        [0, 0, 255],
        [12, 34, 56],
        [200, 100, 50],
    ] {
        let (h, s, v) = rgb_to_hsv(rgb);
        let back = hsv_to_rgb(h, s, v);
        for i in 0..3 {
            assert!(
                (back[i] as i32 - rgb[i] as i32).abs() <= 1,
                "{rgb:?} -> {back:?}"
            );
        }
    }
    assert_eq!(color_choice_name([255, 255, 255]), "White");
    assert_eq!(color_choice_name([1, 2, 3]), "#010203");
    assert_eq!(named_color("White"), [255, 255, 255]);
    assert_eq!(named_color("#010203"), [1, 2, 3]);
    assert_eq!(named_color("010203"), [1, 2, 3]);
    assert_eq!(named_color("bogus"), [128, 128, 128]);
    let mut t = settings::ThemeSettings::default_dark();
    t.ac_accept = "Tab".into();
    assert_eq!(accept_hint(&t), "Tab inserts");
    t.ac_accept = "Enter".into();
    assert_eq!(accept_hint(&t), "Enter inserts");
    t.ac_accept = "Tab or Enter".into();
    assert_eq!(accept_hint(&t), "Tab/Enter inserts");
    let d = settings::ThemeSettings::default_dark();
    assert_eq!(d.custom_colors.len(), 16);
    assert_eq!(d.tab_indicator_pos, "Top");
    assert_eq!(d.tab_indicator_thickness, 2);
    assert!(d.tab_show_close);
    assert!(d.ac_enabled);
    assert_eq!(d.ac_min_prefix, 2);
}

#[test]
fn autocomplete_settings_apply_live_to_trigger_and_candidates() {
    let mut app = make_app(0);
    let anchor = egui::pos2(10.0, 10.0);
    app.settings.completion_fuzzy = false;
    app.settings.theme_config.ac_min_prefix = 3;
    app.settings.custom_completions =
        vec![CustomCompletion::new("main_entry", "", "entry", "function")];
    app.tabs[0].text = "mai".into();
    app.settings.theme_config.ac_enabled = false;
    app.update_completion(3, true, true, false, anchor);
    assert!(app.completion.is_none());

    app.settings.theme_config.ac_enabled = true;
    app.tabs[0].text = "ma".into();
    app.update_completion(2, true, true, false, anchor);
    assert!(app.completion.is_none());
    app.tabs[0].text = "mai".into();
    app.update_completion(3, true, true, false, anchor);
    assert!(app
        .completion
        .as_ref()
        .is_some_and(|p| p.candidates.iter().any(|c| c.label == "main_entry")));

    app.settings.theme_config.ac_min_prefix = 1;
    app.settings.theme_config.ac_max_visible = 1;
    app.tabs[0].text = "s".into();
    app.update_completion(1, true, true, false, anchor);
    assert_eq!(app.completion.as_ref().unwrap().candidates.len(), 1);

    app.settings.theme_config.ac_case_sensitive = true;
    app.settings.theme_config.ac_max_visible = 15;
    app.settings.custom_completions =
        vec![CustomCompletion::new("ZZTop", "", "case test", "macro")];
    app.tabs[0].text = "ZZ".into();
    app.update_completion(2, true, true, false, anchor);
    assert!(app.completion.as_ref().is_some_and(|p| p
        .candidates
        .iter()
        .any(|c| c.label == "ZZTop" && c.kind == completion::Kind::Macro)));
    app.tabs[0].text = "zz".into();
    app.update_completion(2, true, true, false, anchor);
    assert!(app
        .completion
        .as_ref()
        .is_none_or(|p| !p.candidates.iter().any(|c| c.label == "ZZTop")));
}

/// Opens a new tab with unsaved text so closing it needs a confirmation.
fn app_with_unsaved_tab() -> App {
    let mut app = make_app(0);
    if app.tabs.is_empty() {
        app.new_tab();
    }
    app.tabs.truncate(1);
    app.tabs[0].text = "int x;".into();
    app
}

#[test]
fn closing_unsaved_tab_asks_inside_the_app_and_waits() {
    let mut app = app_with_unsaved_tab();
    assert!(!app.close(0));
    let confirm = app.confirm.as_ref().expect("question is shown");
    assert!(confirm.cancel);
    assert!(confirm.text.starts_with("Save changes to"));
    assert_eq!(app.tabs.len(), 1);
}

#[test]
fn answering_no_closes_the_unsaved_tab_without_saving() {
    let mut app = app_with_unsaved_tab();
    let ctx = egui::Context::default();
    assert!(!app.close(0));
    let confirm = app.confirm.take().unwrap();
    app.pending_answer = Some(rfd::MessageDialogResult::No);
    app.resume(&ctx, confirm.resume);
    assert!(app.tabs.is_empty());
    assert!(app.pending_answer.is_none());
}

#[test]
fn cancel_keeps_the_tab_and_a_stale_answer_is_never_reused() {
    let mut app = app_with_unsaved_tab();
    assert!(!app.close(0));
    app.confirm = None; // Cancel just dismisses the question.
    assert_eq!(app.tabs.len(), 1);
    assert!(app.pending_answer.is_none());
    // Asking again shows the question again.
    assert!(!app.close(0));
    assert!(app.confirm.is_some());
}

#[test]
fn quitting_with_unsaved_text_asks_then_quits_after_no() {
    let mut app = app_with_unsaved_tab();
    assert!(!app.shutdown());
    let confirm = app.confirm.take().expect("quit asks first");
    assert!(matches!(confirm.resume, Resume::Quit));
    // After "No" the next shutdown goes through and closes the tab.
    app.pending_answer = Some(rfd::MessageDialogResult::No);
    assert!(app.shutdown());
    assert!(app.tabs.is_empty());
}

#[test]
fn close_all_remembers_it_is_close_all_when_asking() {
    let mut app = app_with_unsaved_tab();
    assert!(!app.close_all());
    assert!(matches!(app.confirm.as_ref().unwrap().resume, Resume::CloseAll));
}
