//! Pages of the Compiler Options dialog.

use super::*;

type Set = crate::settings::CompilerSet;

/// Draws the whole Compiler Options dialog body.
pub(super) fn compiler_page(ui: &mut egui::Ui, app: &mut App, st: &mut OptionsState) {
    let s = &mut app.settings;
    set_picker(ui, s);
    let ai = s.active_set.min(s.compiler_sets.len().saturating_sub(1));
    ui.horizontal(|ui| {
        ui.label("Name:");
        ui.text_edit_singleline(&mut s.compiler_sets[ai].name);
    });
    ui.horizontal(|ui| {
        for (i, label) in ["General", "Settings", "Directories", "Programs"]
            .iter()
            .enumerate()
        {
            ui.selectable_value(&mut st.tab, i, *label);
        }
    });
    ui.separator();
    let c = &mut s.compiler_sets[ai];
    match st.tab {
        0 => general_page(ui, c, &mut s.parameters),
        1 => settings_page(ui, c, &mut st.subtab),
        2 => directories_page(ui, c, &mut st.dtab),
        _ => programs_page(ui, c),
    }
}

/// Compiler-set combo box with New / Copy / Delete.
fn set_picker(ui: &mut egui::Ui, s: &mut settings::Settings) {
    let names: Vec<String> = s.compiler_sets.iter().map(|c| c.name.clone()).collect();
    let mut active = s.active_set.min(names.len().saturating_sub(1));
    let (mut new_set, mut copy_set, mut delete_set) = (false, false, false);
    ui.horizontal(|ui| {
        ui.label("Compiler set to configure");
        egui::ComboBox::from_id_salt("compiler-set")
            .width(300.0)
            .selected_text(&names[active])
            .show_ui(ui, |ui| {
                for (i, name) in names.iter().enumerate() {
                    ui.selectable_value(&mut active, i, name);
                }
            });
        new_set = ui
            .button("New")
            .on_hover_text("Create a new compiler set")
            .clicked();
        copy_set = ui
            .button("Copy")
            .on_hover_text("Duplicate this compiler set")
            .clicked();
        delete_set = ui
            .add_enabled(names.len() > 1, egui::Button::new("Delete"))
            .on_hover_text("Delete this compiler set")
            .clicked();
    });
    if active != s.active_set && active < names.len() {
        s.active_set = active;
    }
    if new_set {
        let n = s.compiler_sets.len() + 1;
        s.compiler_sets.push(Set::new(format!("Compiler Set {n}")));
        s.active_set = s.compiler_sets.len() - 1;
    } else if copy_set {
        let mut copy = s.compiler_sets[s.active_set.min(s.compiler_sets.len() - 1)].clone();
        copy.name.push_str(" Copy");
        s.compiler_sets.push(copy);
        s.active_set = s.compiler_sets.len() - 1;
    } else if delete_set && s.compiler_sets.len() > 1 {
        let at = s.active_set.min(s.compiler_sets.len() - 1);
        s.compiler_sets.remove(at);
        s.active_set = at.min(s.compiler_sets.len() - 1);
    }
}

fn general_page(ui: &mut egui::Ui, c: &mut Set, parameters: &mut String) {
    egui::Grid::new("options-general")
        .num_columns(2)
        .show(ui, |ui| {
            ui.label("Add the following commands when calling the compiler:");
            ui.end_row();
            ui.label("");
            ui.add(
                egui::TextEdit::multiline(&mut c.compiler_flags)
                    .desired_rows(4)
                    .desired_width(f32::INFINITY),
            );
            ui.end_row();
            ui.label("Add the following commands when calling the linker:");
            ui.end_row();
            ui.label("");
            ui.add(
                egui::TextEdit::multiline(&mut c.linker_flags)
                    .desired_rows(4)
                    .desired_width(f32::INFINITY),
            );
            ui.end_row();
            ui.label("Program parameters");
            ui.text_edit_singleline(parameters);
            ui.end_row();
        });
}

/// A grid of yes/no switches that add or remove `flag` in `target`.
fn flag_grid(ui: &mut egui::Ui, id: &str, target: &mut String, rows: &[(&str, &str)]) {
    egui::Grid::new(id).num_columns(2).show(ui, |ui| {
        for (label, flag) in rows {
            yes_no_flag(ui, label, target, flag);
        }
    });
}

fn settings_page(ui: &mut egui::Ui, c: &mut Set, subtab: &mut usize) {
    ui.horizontal(|ui| {
        for (i, label) in [
            "C Options",
            "Code Generation",
            "Warnings",
            "Profiling",
            "Linker",
            "Output",
        ]
        .iter()
        .enumerate()
        {
            ui.selectable_value(subtab, i, *label);
        }
    });
    ui.separator();
    match *subtab {
        0 => flag_grid(
            ui,
            "opt-c",
            &mut c.compiler_flags,
            &[
                ("Support all ANSI standard C programs (-ansi)", "-ansi"),
                (
                    "Do not recognize asm, inline or typeof as a keyword (-fno-asm)",
                    "-fno-asm",
                ),
                (
                    "Imitate traditional C preprocessors (-traditional-cpp)",
                    "-traditional-cpp",
                ),
            ],
        ),
        1 => code_generation_grid(ui, c),
        2 => flag_grid(
            ui,
            "opt-warn",
            &mut c.compiler_flags,
            &[
                ("Inhibit all warning messages (-w)", "-w"),
                ("Show most warnings (-Wall)", "-Wall"),
                ("Show some more warnings (-Wextra)", "-Wextra"),
                ("Check ISO C/C++/C++0x conformance (-pedantic)", "-pedantic"),
                (
                    "Only check the code for syntax errors (-fsyntax-only)",
                    "-fsyntax-only",
                ),
                ("Make all warnings into errors (-Werror)", "-Werror"),
                (
                    "Abort compilation on first error (-Wfatal-errors)",
                    "-Wfatal-errors",
                ),
            ],
        ),
        3 => flag_grid(
            ui,
            "opt-prof",
            &mut c.compiler_flags,
            &[("Generate profiling info for analysis (-pg)", "-pg")],
        ),
        4 => flag_grid(
            ui,
            "opt-link",
            &mut c.linker_flags,
            &[
                ("Link an Objective C program (-lobjc)", "-lobjc"),
                ("Generate debugging information (-g3)", "-g3"),
                (
                    "Do not use standard system libraries (-nostdlib)",
                    "-nostdlib",
                ),
                ("Do not create a console window (-mwindows)", "-mwindows"),
                ("Strip executable (-s)", "-s"),
            ],
        ),
        _ => flag_grid(
            ui,
            "opt-out",
            &mut c.compiler_flags,
            &[
                (
                    "Put comments in generated assembly code (-fverbose-asm)",
                    "-fverbose-asm",
                ),
                ("Do not assemble, but output assembler code (-S)", "-S"),
                (
                    "Use pipes instead of temporary files during compilation (-pipe)",
                    "-pipe",
                ),
            ],
        ),
    }
    ui.separator();
    ui.horizontal(|ui| {
        ui.label("For more information about GCC's options, please visit");
        ui.hyperlink_to(
            "GCC Option Summary",
            "https://gcc.gnu.org/onlinedocs/gcc/Option-Summary.html",
        );
    });
}

fn code_generation_grid(ui: &mut egui::Ui, c: &mut Set) {
    egui::Grid::new("opt-codegen")
        .num_columns(2)
        .show(ui, |ui| {
            ui.label("Optimize for the following machine (-march)");
            ui.text_edit_singleline(&mut c.march);
            ui.end_row();
            ui.label("Optimize less, while maintaining full compatibility (-mtune)");
            ui.text_edit_singleline(&mut c.mtune);
            ui.end_row();
            ui.label("Optimization level (-Ox)");
            let current = opt_level(&c.compiler_flags);
            let mut selected = current.clone();
            egui::ComboBox::from_id_salt("opt-level")
                .selected_text(if current.is_empty() {
                    "(none)"
                } else {
                    &current
                })
                .show_ui(ui, |ui| {
                    for level in ["", "-O0", "-O1", "-O2", "-O3", "-Os", "-Ofast"] {
                        ui.selectable_value(
                            &mut selected,
                            level.into(),
                            if level.is_empty() { "(none)" } else { level },
                        );
                    }
                });
            if selected != current {
                set_opt_level(&mut c.compiler_flags, &selected);
            }
            ui.end_row();
            ui.label("Compile with the following pointer width (-mx)");
            egui::ComboBox::from_id_salt("ptr-width")
                .selected_text(if c.pointer_width.is_empty() {
                    "Default"
                } else {
                    &c.pointer_width
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut c.pointer_width, String::new(), "Default");
                    ui.selectable_value(&mut c.pointer_width, "-m32".into(), "32-bit (-m32)");
                    ui.selectable_value(&mut c.pointer_width, "-m64".into(), "64-bit (-m64)");
                });
            ui.end_row();
            ui.label("Language standard (-std)");
            egui::ComboBox::from_id_salt("std")
                .selected_text(if c.standard.is_empty() {
                    "Default"
                } else {
                    &c.standard
                })
                .show_ui(ui, |ui| {
                    for std in [
                        "", "c89", "c99", "c11", "c17", "c++98", "c++11", "c++14", "c++17", "c++20",
                    ] {
                        ui.selectable_value(
                            &mut c.standard,
                            std.into(),
                            if std.is_empty() { "Default" } else { std },
                        );
                    }
                });
            ui.end_row();
        });
}

fn directories_page(ui: &mut egui::Ui, c: &mut Set, dtab: &mut usize) {
    ui.horizontal(|ui| {
        for (i, label) in ["Binaries", "Libraries", "C Includes", "C++ Includes"]
            .iter()
            .enumerate()
        {
            ui.selectable_value(dtab, i, *label);
        }
    });
    ui.separator();
    let field = match *dtab {
        0 => &mut c.binary_dirs,
        1 => &mut c.library_dirs,
        2 => &mut c.c_includes,
        _ => &mut c.cpp_includes,
    };
    list_editor(ui, &format!("compiler-{dtab}"), field);
}

fn programs_page(ui: &mut egui::Ui, c: &mut Set) {
    ui.label("You may want to change the program filenames that are used in Dev-C++ (for example when using a cross compiler):");
    ui.add_space(6.0);
    egui::Grid::new("opt-progs").num_columns(2).show(ui, |ui| {
        let prog = |ui: &mut egui::Ui, label: &str, value: &mut String| {
            ui.label(label);
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(value).desired_width(250.0));
                if ui.button("...").clicked() {
                    if let Some(f) = rfd::FileDialog::new().pick_file() {
                        *value = f.display().to_string();
                    }
                }
            });
            ui.end_row();
        };
        prog(ui, "gcc:", &mut c.gcc_program);
        prog(ui, "g++:", &mut c.gxx_program);
        prog(ui, "make:", &mut c.make_program);
        prog(ui, "gdb:", &mut c.gdb_program);
        prog(ui, "windres:", &mut c.windres_program);
        prog(ui, "gprof:", &mut c.gprof_program);
    });
}
