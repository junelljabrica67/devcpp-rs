//! The small Options dialogs: project, template, shortcuts, tools,
//! packages, print setup and the window list.

use super::*;

pub(super) fn project_page(ui: &mut egui::Ui, app: &mut App) {
    egui::Grid::new("options-project")
        .num_columns(2)
        .show(ui, |ui| {
            let [c, cpp, link] = &mut app.project_flags;
            ui.label("C compiler flags");
            ui.text_edit_singleline(c);
            ui.end_row();
            ui.label("C++ compiler flags");
            ui.text_edit_singleline(cpp);
            ui.end_row();
            ui.label("Linker flags (e.g. -lm)");
            ui.text_edit_singleline(link);
            ui.end_row();
        });
}

pub(super) fn template_page(ui: &mut egui::Ui, st: &mut OptionsState) {
    ui.label("Choose a project template:");
    ui.add_space(4.0);
    let templates = [
        "Console Application (C++)",
        "Console Application (C)",
        "Empty Project",
        "Static Library",
        "Shared Library",
    ];
    for (i, name) in templates.iter().enumerate() {
        ui.radio_value(&mut st.tab, i, *name);
    }
    ui.add_space(4.0);
    ui.weak("You will be asked where to save the new project.");
}

pub(super) fn shortcuts_page(ui: &mut egui::Ui, app: &mut App) {
    let defaults = crate::app::default_shortcuts();
    let mut list = if app.settings.shortcuts.is_empty() {
        defaults.clone()
    } else {
        app.settings.shortcuts.clone()
    };
    egui::ScrollArea::vertical()
        .max_height(360.0)
        .show(ui, |ui| {
            egui::Grid::new("shortcut-list")
                .num_columns(2)
                .striped(true)
                .show(ui, |ui| {
                    for (name, key) in &mut list {
                        ui.label(name.as_str());
                        ui.add(egui::TextEdit::singleline(key).desired_width(160.0));
                        ui.end_row();
                    }
                });
        });
    if ui.button("Reset Defaults").clicked() {
        list = defaults;
    }
    app.settings.shortcuts = list;
}

pub(super) fn tools_page(ui: &mut egui::Ui, app: &mut App, st: &mut OptionsState) {
    let tools = &mut app.settings.custom_tools;
    st.selection = st.selection.min(tools.len().saturating_sub(1));
    ui.horizontal(|ui| {
        if ui.button("Add Tool").clicked() {
            tools.push(crate::settings::CustomTool {
                name: format!("Tool {}", tools.len() + 1),
                ..Default::default()
            });
            st.selection = tools.len() - 1;
        }
        if ui
            .add_enabled(!tools.is_empty(), egui::Button::new("Delete Tool"))
            .clicked()
            && st.selection < tools.len()
        {
            tools.remove(st.selection);
            st.selection = st.selection.min(tools.len().saturating_sub(1));
        }
    });
    ui.separator();
    let Some(t) = tools.get_mut(st.selection) else {
        ui.weak("No custom tools. Click Add Tool to create one.");
        return;
    };
    egui::Grid::new("tool-edit").num_columns(2).show(ui, |ui| {
        ui.label("Name");
        ui.text_edit_singleline(&mut t.name);
        ui.end_row();
        ui.label("Command");
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut t.command).desired_width(320.0));
            if ui.button("...").clicked() {
                if let Some(f) = rfd::FileDialog::new().pick_file() {
                    t.command = f.display().to_string();
                }
            }
        });
        ui.end_row();
        ui.label("Arguments");
        ui.text_edit_singleline(&mut t.arguments);
        ui.end_row();
        ui.label("Working directory");
        ui.text_edit_singleline(&mut t.workdir);
        ui.end_row();
    });
}

pub(super) fn package_page(ui: &mut egui::Ui, st: &mut OptionsState) {
    ui.label("Common development packages (uses pacman/apt-get through pkexec):");
    ui.separator();
    let packages = [
        ("gcc", "GNU C compiler"),
        ("g++", "GNU C++ compiler"),
        ("gdb", "GNU debugger"),
        ("make", "Build automation tool"),
        ("gtk3", "GTK 3 development files"),
        ("xterm", "Terminal emulator"),
        ("astyle", "Source code formatter"),
        ("valgrind", "Memory debugging and profiling"),
        ("cmake", "Cross-platform build system"),
        ("git", "Version control system"),
    ];
    egui::ScrollArea::vertical()
        .max_height(380.0)
        .show(ui, |ui| {
            egui::Grid::new("packages")
                .num_columns(3)
                .striped(true)
                .show(ui, |ui| {
                    for (name, desc) in packages {
                        ui.strong(name);
                        ui.label(desc);
                        if package_installed(name) {
                            ui.label(
                                egui::RichText::new("Installed")
                                    .color(egui::Color32::from_rgb(0x20, 0x80, 0x20)),
                            );
                        } else if ui.button("Install").clicked() {
                            st.install = Some(name.to_string());
                        }
                        ui.end_row();
                    }
                });
        });
}

pub(super) fn print_setup_page(ui: &mut egui::Ui, app: &mut App) {
    let s = &mut app.settings;
    egui::Grid::new("print-setup")
        .num_columns(2)
        .show(ui, |ui| {
            ui.label("Paper size");
            egui::ComboBox::from_id_salt("paper")
                .selected_text(&s.print_paper)
                .show_ui(ui, |ui| {
                    for paper in ["A4", "Letter", "Legal"] {
                        ui.selectable_value(&mut s.print_paper, paper.into(), paper);
                    }
                });
            ui.end_row();
            ui.label("Landscape orientation");
            ui.checkbox(&mut s.print_landscape, "");
            ui.end_row();
            ui.label("Browser program");
            ui.text_edit_singleline(&mut s.browser_program);
            ui.end_row();
        });
}

pub(super) fn window_list_page(ui: &mut egui::Ui, app: &App, st: &mut OptionsState) {
    ui.label("Open files:");
    ui.separator();
    if app.tabs.is_empty() {
        ui.weak("No files are open.");
    }
    for (i, t) in app.tabs.iter().enumerate() {
        let path = t
            .path
            .as_ref()
            .map_or("(not saved)".to_string(), |p| p.display().to_string());
        let label = format!("{}{}", if i == app.active { "● " } else { "  " }, t.name);
        if ui
            .selectable_label(i == app.active, label)
            .on_hover_text(path)
            .clicked()
        {
            st.chose_tab = Some(i);
        }
    }
}

pub(super) fn editor_page(ui: &mut egui::Ui, app: &mut App, st: &mut OptionsState) {
    ui.set_min_width(860.0);
    ui.set_min_height(470.0);
    let labels: Vec<&str> = (0..8).map(|i| editor_tab(i).title()).collect();
    tab_strip(ui, &labels, &mut st.tab);
    if st.tab > 7 {
        st.tab = 0;
    }
    let mut state = TabState {
        subtab: st.subtab,
        selection: st.selection,
    };
    editor_tab(st.tab).show(ui, &mut app.settings, &mut state);
    st.subtab = state.subtab;
    st.selection = state.selection;
}

pub(super) fn environment_page(ui: &mut egui::Ui, app: &mut App, st: &mut OptionsState) {
    ui.set_min_width(500.0);
    ui.set_min_height(400.0);
    let labels: Vec<&str> = (0..4).map(|i| environment_tab(i).title()).collect();
    tab_strip(ui, &labels, &mut st.tab);
    if st.tab > 3 {
        st.tab = 0;
    }
    let mut state = TabState {
        subtab: st.subtab,
        selection: st.selection,
    };
    environment_tab(st.tab).show(ui, &mut app.settings, &mut state);
    st.selection = state.selection;
    if st.tab == 1 {
        st.reset_settings = true;
    }
}
