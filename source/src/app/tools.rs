//! Miscellaneous tools: search in files, AStyle, print, profile, exports and custom tools.

use super::*;

impl App {
    /// Shows the generated Makefile for the current project.
    pub(crate) fn view_makefile(&mut self) {
        let Some(plan) = self.plan(false, false) else {
            self.notice = Some("Open a source file or project first.".into());
            return;
        };
        self.log = compiler::makefile(&plan);
        self.pane = Pane::Log;
    }

    /// Opens the matching header or source file.
    pub(crate) fn swap_header_source(&mut self) {
        let Some(path) = self.current_path() else {
            self.notice = Some("Save the file first to swap header/source.".into());
            return;
        };
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        let candidates: &[&str] = match ext.as_str() {
            "cpp" | "cc" | "cxx" | "c++" => &["h", "hpp", "hh", "hxx"],
            "h" | "hpp" | "hh" | "hxx" => &["cpp", "cc", "cxx", "c++"],
            "c" => &["h"],
            _ => &[],
        };
        for candidate in candidates {
            let mut other = path.clone();
            other.set_extension(candidate);
            if other.is_file() {
                self.open(other);
                return;
            }
        }
        self.notice = Some("No matching header/source file found.".into());
    }

    /// Scans open and project files for TODO markers.
    pub(crate) fn scan_todos(&mut self) {
        self.results.clear();
        let mut files: Vec<PathBuf> = self.project.as_ref().map(|p| p.files()).unwrap_or_default();
        for t in &self.tabs {
            if let Some(p) = t.path.as_ref().filter(|p| !files.contains(p)) {
                files.push(p.clone());
            }
        }
        for file in files {
            let open = self
                .tabs
                .iter()
                .find(|t| t.path.as_ref() == Some(&file))
                .map(|t| t.text.clone());
            let Some(text) = open.or_else(|| std::fs::read_to_string(&file).ok()) else {
                continue;
            };
            for (n, line) in text.lines().enumerate() {
                if line.contains("TODO") || line.contains("FIXME") || line.contains("XXX") {
                    self.results
                        .push((file.clone(), n + 1, line.trim().to_string()));
                }
            }
        }
        self.pane = Pane::Results;
    }

    /// Replaces matches across open and project files.
    pub(crate) fn replace_in_files(&mut self) {
        let mut files: Vec<PathBuf> = self.project.as_ref().map(|p| p.files()).unwrap_or_default();
        for t in &self.tabs {
            if let Some(p) = t.path.as_ref().filter(|p| !files.contains(p)) {
                files.push(p.clone());
            }
        }
        let (mut total, mut changed_files) = (0usize, 0usize);
        for file in files {
            if let Some(i) = self
                .tabs
                .iter()
                .position(|t| t.path.as_ref() == Some(&file))
            {
                let tab = &mut self.tabs[i];
                let count = tab.text.matches(&self.find).count();
                if count > 0 {
                    let before = tab.text.clone();
                    tab.text = tab.text.replace(&self.find, &self.replacement);
                    crate::ui::editor::fold::remap_after_change(
                        &mut tab.collapsed_folds,
                        &before,
                        &tab.text,
                    );
                    total += count;
                    changed_files += 1;
                }
            } else if let Ok(text) = std::fs::read_to_string(&file) {
                let count = text.matches(&self.find).count();
                if count > 0
                    && std::fs::write(&file, text.replace(&self.find, &self.replacement)).is_ok()
                {
                    total += count;
                    changed_files += 1;
                }
            }
        }
        self.notice = Some(format!(
            "Replaced {total} occurrence(s) in {changed_files} file(s)"
        ));
    }

    /// Shows document properties for the active tab in a notice.
    pub(crate) fn show_properties(&mut self) {
        let Some(tab) = self.tabs.get(self.active) else {
            return;
        };
        let path = tab
            .path
            .as_ref()
            .map_or("(not saved)".to_string(), |p| p.display().to_string());
        let bytes = tab
            .path
            .as_ref()
            .and_then(|p| std::fs::metadata(p).ok())
            .map_or(tab.text.len(), |m| m.len() as usize);
        let info = format!(
            "Name: {}\nPath: {}\nLines: {}\nCharacters: {}\nBytes: {}\nModified: {}\nBreakpoints: {}",
            tab.name, path, tab.text.split('\n').count(), tab.text.chars().count(), bytes,
            if tab.modified() { "yes" } else { "no" }, tab.breakpoints.len()
        );
        self.notice = Some(info);
    }

    /// Moves the editor to the next breakpoint.
    pub(crate) fn goto_breakpoint(&mut self) {
        let Some(tab) = self.tabs.get(self.active) else {
            return;
        };
        let line = tab
            .breakpoints
            .iter()
            .find(|&&b| b > tab.cursor.0)
            .copied()
            .or_else(|| tab.breakpoints.iter().next().copied());
        match line {
            Some(line) => self.goto = Some((line, 1, 0)),
            None => self.notice = Some("No breakpoints in this file.".into()),
        }
    }

    /// Shows the built-in help notice.
    pub(crate) fn help_text(&mut self) {
        self.notice = Some(
            "DevCpp-RS\n\nF9 Compile, F10 Run, F11 Compile & Run, F12 Rebuild\nF4 Breakpoint, F5 Debug/Continue, F6 Stop, F7 Next Line, F8 Step Into\nCtrl+Space: code completion\nCtrl+F: Find, Ctrl+R: Replace, Ctrl+G: Goto Line, Ctrl+Q: Swap Header/Source\nCtrl+F9: Syntax Check Current File\nCtrl+Tab / Ctrl+Shift+Tab: next/previous tab\n\nMore help is available in the README and the Dev-C++ 5.11 documentation online."
                .into(),
        );
    }

    /// Shows the tip of the day notice.
    pub(crate) fn tip_of_day(&mut self) {
        self.notice = Some(
            "Tip Of The Day\n\nWhile typing an identifier, use Ctrl+Space to open code completion. Highlight a suggestion to see its signature and description, then press Enter or Tab to insert it."
                .into(),
        );
    }

    /// Searches the open files and the project's files.
    pub(crate) fn find_in_files(&mut self) {
        self.results.clear();
        let mut files: Vec<PathBuf> = self.project.as_ref().map(|p| p.files()).unwrap_or_default();
        for t in &self.tabs {
            if let Some(p) = t.path.as_ref().filter(|p| !files.contains(p)) {
                files.push(p.clone());
            }
        }
        for file in files {
            let open = self
                .tabs
                .iter()
                .find(|t| t.path.as_ref() == Some(&file))
                .map(|t| t.text.clone());
            let Some(text) = open.or_else(|| std::fs::read_to_string(&file).ok()) else {
                continue;
            };
            for (n, line) in text.lines().enumerate() {
                if line.contains(&self.find) {
                    self.results
                        .push((file.clone(), n + 1, line.trim().to_string()));
                }
            }
        }
        self.pane = Pane::Results;
    }

    /// Formats the active source file using AStyle.
    pub(crate) fn format_source(&mut self) {
        use std::io::Write;
        use std::process::{Command, Stdio};
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        let child = Command::new("astyle")
            .args(["--style=allman", "--indent=spaces=4"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn();
        let Ok(mut child) = child else {
            self.notice =
                Some("AStyle is not installed. Install it with: sudo pacman -S astyle".into());
            return;
        };
        let mut input = child.stdin.take().expect("piped");
        let text = tab.text.clone();
        let writer = std::thread::spawn(move || input.write_all(text.as_bytes()));
        let out = child.wait_with_output();
        let wrote = writer.join().is_ok_and(|r| r.is_ok());
        match out {
            Ok(o) if wrote && o.status.success() => match String::from_utf8(o.stdout) {
                Ok(s) => {
                    let before = std::mem::replace(&mut tab.text, s);
                    crate::ui::editor::fold::remap_after_change(
                        &mut tab.collapsed_folds,
                        &before,
                        &tab.text,
                    );
                }
                Err(_) => self.notice = Some("AStyle returned unreadable text".into()),
            },
            _ => self.notice = Some("AStyle failed; the file is unchanged".into()),
        }
    }

    /// Opens the file as a page in the web browser, which can print it.
    pub(crate) fn print(&mut self) {
        let Some(tab) = self.tabs.get(self.active) else {
            return;
        };
        let Some(home) = std::env::var_os("HOME") else {
            return;
        };
        let dir = Path::new(&home).join(".cache/devcpp-rs");
        let page = dir.join("print.html");
        let paper = if self.settings.print_paper.trim().is_empty() {
            "A4"
        } else {
            self.settings.print_paper.trim()
        };
        let orient = if self.settings.print_landscape {
            "landscape"
        } else {
            "portrait"
        };
        let html = format!("<!DOCTYPE html><meta charset=utf-8><title>{0}</title><style>@page {{ size: {2} {3}; margin: 12mm; }} pre {{ white-space: pre-wrap; font: 10pt monospace; }}</style><h3>{0}</h3><pre>{1}</pre><script>print()</script>",
            escape_html(&tab.name), escape_html(&tab.text), escape_html(paper), orient);
        let browser = if self.settings.browser_program.trim().is_empty() {
            "xdg-open"
        } else {
            self.settings.browser_program.trim()
        };
        let done = std::fs::create_dir_all(&dir)
            .and_then(|_| std::fs::write(&page, html))
            .and_then(|_| std::process::Command::new(browser).arg(&page).spawn());
        match done {
            Ok(mut c) => {
                std::thread::spawn(move || c.wait());
            }
            Err(e) => self.notice = Some(format!("Cannot print: {e}")),
        }
    }

    /// Starts a profiling build for the current project.
    pub(crate) fn profile(&mut self) {
        let Some(program) = self.program() else {
            return;
        };
        let dir = program.parent().unwrap_or(Path::new("."));
        if !dir.join("gmon.out").is_file() {
            self.notice = Some("No profile data yet. Use Execute > Compile for Profiling, run the program, then try again.".into());
            return;
        }
        let gprof = tool(&self.settings.active().gprof_program, "gprof");
        let out = std::process::Command::new(&gprof)
            .arg("-b")
            .arg(&program)
            .arg(dir.join("gmon.out"))
            .output();
        match out {
            Ok(o) => {
                self.log = String::from_utf8_lossy(if o.status.success() {
                    &o.stdout
                } else {
                    &o.stderr
                })
                .into_owned();
                self.pane = Pane::Log;
            }
            Err(e) => self.notice = Some(format!("Cannot start gprof: {e}")),
        }
    }

    /// Saves the project to a newly chosen path.
    pub(crate) fn save_project_as(&mut self) {
        let Some(p) = &mut self.project else {
            self.notice = Some("No project is open.".into());
            return;
        };
        let Some(path) = rfd::FileDialog::new()
            .set_file_name(
                p.path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
            )
            .add_filter("Dev-C++ project", &["dev"])
            .save_file()
        else {
            return;
        };
        let path = if path.extension().is_none() {
            path.with_extension("dev")
        } else {
            path
        };
        if let Err(e) = p.save_as(path) {
            self.notice = Some(format!("Cannot save the project: {e}"));
        }
    }

    /// Creates a class header and source pair and adds them to the project.
    pub(crate) fn create_class(&mut self, name: &str) {
        let name = name.trim();
        let valid = !name.is_empty()
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && !name.starts_with(|c: char| c.is_ascii_digit());
        if !valid {
            self.notice = Some(
                "Enter a valid C++ class name (letters, digits, underscore; no leading digit)."
                    .into(),
            );
            return;
        }
        let dir = self
            .project
            .as_ref()
            .map(|p| p.dir().to_path_buf())
            .or_else(|| {
                self.current_path()
                    .and_then(|p| p.parent().map(Path::to_path_buf))
            })
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Documents")))
            .unwrap_or_else(|| PathBuf::from("."));
        let header = dir.join(format!("{name}.h"));
        let source = dir.join(format!("{name}.cpp"));
        if header.exists() || source.exists() {
            self.notice = Some(format!(
                "{name}.h or {name}.cpp already exists.",
                name = name
            ));
            return;
        }
        let guard: String = format!("{}_H", name.to_uppercase());
        let h = format!(
            "#ifndef {guard}\n#define {guard}\n\nclass {name} {{\npublic:\n\t{name}();\n\t~{name}();\n}};\n\n#endif\n"
        );
        let cpp = format!(
            "#include \"{name}.h\"\n\n{name}::{name}() {{\n}}\n\n{name}::~{name}() {{\n}}\n"
        );
        if let Err(e) = std::fs::create_dir_all(&dir)
            .and_then(|_| std::fs::write(&header, h))
            .and_then(|_| std::fs::write(&source, cpp))
        {
            self.notice = Some(format!("Cannot create the class files: {e}"));
            return;
        }
        if let Some(p) = &mut self.project {
            p.add(&header);
            p.add(&source);
            self.save_project();
        }
        self.open(source);
        self.open(header);
    }

    /// Imports source files from a Visual C++ project.
    pub(crate) fn import_msvc(&mut self) {
        let Some(file) = rfd::FileDialog::new()
            .add_filter("Visual C++ project", &["vcxproj", "vcproj", "dsp"])
            .pick_file()
        else {
            return;
        };
        let Ok(text) = std::fs::read_to_string(&file) else {
            self.notice = Some("Cannot read the Visual C++ project.".into());
            return;
        };
        let dir = file.parent().unwrap_or(Path::new(".")).to_path_buf();
        let mut files: Vec<PathBuf> = Vec::new();
        let attr = |line: &str, key: &str| -> Option<String> {
            let pat = format!("{key}=\"");
            let start = line.find(&pat)? + pat.len();
            let end = line[start..].find('"')?;
            Some(line[start..start + end].to_string())
        };
        for line in text.lines() {
            let line = line.trim();
            let raw = if line.starts_with("<ClCompile") || line.starts_with("<ClInclude") {
                attr(line, "Include")
            } else {
                line.strip_prefix("SOURCE=").map(|v| v.trim().to_string())
            };
            let Some(raw) = raw else { continue };
            let cleaned = raw
                .replace("$(ProjectDir)", "")
                .replace("$(InputDir)", "")
                .replace('\\', "/");
            let path = if Path::new(&cleaned).is_absolute() {
                PathBuf::from(cleaned)
            } else {
                dir.join(cleaned)
            };
            if path.is_file() && !files.contains(&path) {
                files.push(path);
            }
        }
        if files.is_empty() {
            self.notice = Some("No source files were found in that Visual C++ project.".into());
            return;
        }
        let name = file
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let dev = file.with_extension("dev");
        let is_cpp = files
            .iter()
            .any(|f| f.extension().is_some_and(|e| e != "c"));
        let mut project = Project::new(dev.clone(), &name, Kind::Executable, is_cpp);
        for f in files {
            project.add(&f);
        }
        if let Err(e) = project.save() {
            self.notice = Some(format!("Cannot save the imported project: {e}"));
            return;
        }
        self.open_project(dev);
        self.notice = Some(format!("Imported {name} as a Dev-C++ project."));
    }

    /// Exports a Makefile for the current project.
    pub(crate) fn export_makefile(&mut self) {
        let Some(plan) = self.plan(false, false) else {
            self.notice = Some("Open a source file or project first.".into());
            return;
        };
        let Some(path) = rfd::FileDialog::new().set_file_name("Makefile").save_file() else {
            return;
        };
        if let Err(e) = std::fs::write(&path, compiler::makefile(&plan)) {
            self.notice = Some(format!("Cannot export the Makefile: {e}"));
        }
    }

    /// Exports the active source file as HTML.
    pub(crate) fn export_html(&mut self) {
        let Some(tab) = self.tabs.get(self.active) else {
            self.notice = Some("Open a file to export.".into());
            return;
        };
        let Some(path) = rfd::FileDialog::new()
            .set_file_name(format!("{}.html", tab.name))
            .add_filter("HTML", &["html", "htm"])
            .save_file()
        else {
            return;
        };
        let html = format!(
            "<!DOCTYPE html><meta charset=utf-8><title>{0}</title><h3>{0}</h3><pre>{1}</pre>",
            escape_html(&tab.name),
            escape_html(&tab.text)
        );
        if let Err(e) = std::fs::write(path, html) {
            self.notice = Some(format!("Cannot export HTML: {e}"));
        }
    }

    /// Runs a user-configured tool command.
    pub(crate) fn run_custom_tool(&mut self, index: usize) {
        let Some(tool) = self.settings.custom_tools.get(index).cloned() else {
            return;
        };
        if tool.command.trim().is_empty() {
            self.notice = Some("This tool has no command configured.".into());
            return;
        }
        let line = if tool.arguments.trim().is_empty() {
            tool.command.clone()
        } else {
            format!("{} {}", tool.command, tool.arguments)
        };
        let mut cmd = std::process::Command::new("sh");
        cmd.arg("-c").arg(line);
        if !tool.workdir.trim().is_empty() {
            cmd.current_dir(&tool.workdir);
        }
        for entry in self.settings.environment.lines() {
            if let Some((k, v)) = entry.split_once('=') {
                cmd.env(k.trim(), v.trim());
            }
        }
        match cmd.spawn() {
            Ok(mut child) => {
                std::thread::spawn(move || child.wait());
            }
            Err(e) => self.notice = Some(format!("Cannot start {}: {e}", tool.name)),
        }
    }
}
