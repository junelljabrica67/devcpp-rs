//! Building, running, autosave and process lifecycle.

use super::*;
use std::sync::mpsc::channel;

impl App {
    /// The program that Run and Debug start.
    pub(crate) fn program(&self) -> Option<PathBuf> {
        match &self.project {
            Some(p) => (p.kind() == Kind::Executable).then(|| p.output()),
            None => self.current_path().map(|p| compiler::target(&p)),
        }
    }

    /// Saves what the build needs. False if the user cancelled.
    pub(crate) fn save_for_build(&mut self) -> bool {
        if self.project.is_none() {
            let Some(tab) = self.tabs.get(self.active) else {
                return false;
            };
            return (!tab.modified() && tab.path.is_some()) || self.save(self.active, false);
        }
        for i in 0..self.tabs.len() {
            if self.tabs[i].modified() && self.tabs[i].path.is_some() && !self.save(i, false) {
                return false;
            }
        }
        true
    }

    /// Builds the compiler invocation plan for the current document or project.
    pub(crate) fn plan(&self, syntax_only: bool, profile: bool) -> Option<Build> {
        let s = &self.settings;
        let c = s.active();
        let mut common = words(&c.compiler_flags);
        let debug = self.debug_start || matches!(self.profile, 1 | 2 | 4 | 5);
        if debug {
            common.push("-g3".into());
        }
        if profile || matches!(self.profile, 2 | 5) {
            common.push("-pg".into());
        }
        if self.profile >= 3 {
            common.push("-m32".into());
        } else if !c.pointer_width.is_empty() {
            common.push(c.pointer_width.clone());
        }
        if !c.march.is_empty() {
            common.push(format!("-march={}", c.march));
        }
        if !c.mtune.is_empty() {
            common.push(format!("-mtune={}", c.mtune));
        }
        let (mut cflags, mut cxxflags) = (common.clone(), common);
        for dir in dirs(&c.c_includes) {
            cflags.push(format!("-I{dir}"));
        }
        for dir in dirs(&c.cpp_includes) {
            cxxflags.push(format!("-I{dir}"));
        }
        if !c.standard.is_empty() {
            cxxflags.push(format!("-std={}", c.standard));
        }
        let mut ldflags = words(&c.linker_flags);
        for dir in dirs(&c.library_dirs) {
            ldflags.push(format!("-L{dir}"));
        }
        if profile || matches!(self.profile, 2 | 5) {
            ldflags.push("-pg".into());
        }
        if self.profile >= 3 {
            ldflags.push("-m32".into());
        }
        let (sources, output, kind) = match &self.project {
            Some(p) => {
                cflags.extend(words(&p.flags("Compiler")));
                cxxflags.extend(words(&p.flags("CppCompiler")));
                ldflags.extend(words(&p.flags("Linker")));
                (p.sources(), p.output(), p.kind())
            }
            None => {
                let source = self.current_path()?;
                let output = compiler::target(&source);
                (vec![source], output, Kind::Executable)
            }
        };
        Some(Build {
            sources,
            output,
            kind,
            cflags,
            cxxflags,
            ldflags,
            syntax_only,
            gcc: tool(&c.gcc_program, "gcc"),
            gxx: tool(&c.gxx_program, "g++"),
            bin_dirs: dirs(&c.binary_dirs),
        })
    }

    /// Starts a background compile job and records its state.
    pub(crate) fn begin_job(&mut self, ctx: &egui::Context, plan: Build, program: Option<PathBuf>) {
        let (send, receive) = channel();
        let ctx = ctx.clone();
        let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let thread_cancel = cancel.clone();
        std::thread::spawn(move || {
            let _ = send.send(compiler::build_cancellable(&plan, &thread_cancel));
            ctx.request_repaint();
        });
        self.messages.clear();
        self.completion = None;
        self.log = "Compiling...".into();
        self.pane = Pane::Log;
        self.job = Some(Job {
            receive,
            program,
            cancel,
        });
        if self.settings.show_progress {
            self.progress_open = true;
            self.progress_text = "Compiling...".into();
        }
    }

    /// Aborts an in-progress build and kills its compiler child process.
    pub(crate) fn abort_job(&mut self) {
        if let Some(job) = self.job.take() {
            job.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
            self.log.push_str("\nCompilation aborted.\n");
            self.pane = Pane::Log;
            if self.settings.show_progress {
                self.progress_text = "Compilation aborted.".into();
                if self.settings.auto_close_progress {
                    self.progress_open = false;
                }
            }
        }
    }

    /// Starts a build, optionally running the resulting program.
    pub(crate) fn start_build(
        &mut self,
        ctx: &egui::Context,
        then_run: bool,
        syntax_only: bool,
        profile: bool,
    ) {
        if self.job.is_some() || !self.save_for_build() {
            return;
        }
        let Some(plan) = self.plan(syntax_only, profile) else {
            return;
        };
        let program = (then_run && plan.kind == Kind::Executable).then(|| plan.output.clone());
        self.begin_job(ctx, plan, program);
    }

    /// Runs a syntax-only check on the active source file.
    pub(crate) fn syntax_check_current(&mut self, ctx: &egui::Context) {
        if self.job.is_some() || !self.save_for_build() {
            return;
        }
        let Some(source) = self.current_path() else {
            self.notice = Some("Save the file first, then run Syntax Check Current File.".into());
            return;
        };
        let s = &self.settings;
        let c = s.active();
        let mut common = words(&c.compiler_flags);
        let mut cflags = common.clone();
        for dir in dirs(&c.c_includes) {
            cflags.push(format!("-I{dir}"));
        }
        for dir in dirs(&c.cpp_includes) {
            common.push(format!("-I{dir}"));
        }
        if !c.standard.is_empty() {
            common.push(format!("-std={}", c.standard));
        }
        if !c.march.is_empty() {
            cflags.push(format!("-march={}", c.march));
            common.push(format!("-march={}", c.march));
        }
        if !c.mtune.is_empty() {
            cflags.push(format!("-mtune={}", c.mtune));
            common.push(format!("-mtune={}", c.mtune));
        }
        if self.profile >= 3 {
            cflags.push("-m32".into());
            common.push("-m32".into());
        }
        let plan = Build {
            sources: vec![source.clone()],
            output: compiler::target(&source),
            kind: Kind::Executable,
            cflags,
            cxxflags: common,
            ldflags: Vec::new(),
            syntax_only: true,
            gcc: tool(&c.gcc_program, "gcc"),
            gxx: tool(&c.gxx_program, "g++"),
            bin_dirs: dirs(&c.binary_dirs),
        };
        self.begin_job(ctx, plan, None);
    }

    /// Compiles or syntax-checks the current document or project.
    pub(crate) fn compile(&mut self, ctx: &egui::Context, then_run: bool, syntax_only: bool) {
        self.start_build(ctx, then_run, syntax_only, false);
    }

    /// Polls a running compilation job for messages and completion.
    pub(crate) fn poll(&mut self, ctx: &egui::Context) {
        let Some(job) = &self.job else { return };
        let Ok(out) = job.receive.try_recv() else {
            return;
        };
        let program = job.program.clone();
        self.job = None;
        let debug = std::mem::take(&mut self.debug_start);
        self.log = out.log;
        if out.cancelled {
            self.pane = Pane::Log;
            self.messages.clear();
            if self.settings.show_progress {
                self.progress_text = "Compilation aborted.".into();
                if self.settings.auto_close_progress {
                    self.progress_open = false;
                }
            }
            return;
        }
        self.pane = if out.messages.is_empty() {
            Pane::Log
        } else {
            Pane::Compiler
        };
        let first_error = out
            .messages
            .iter()
            .find(|m| m.severity == Severity::Error && m.file.is_file())
            .or_else(|| out.messages.iter().find(|m| m.file.is_file()))
            .cloned();
        self.messages = out.messages;
        if !out.success {
            if let Some(message) = first_error {
                self.open(message.file);
                self.goto = Some((message.line, message.col.max(1), 0));
                self.completion = None;
                self.completion_suppress = None;
            }
        }
        if self.settings.show_progress {
            if self.settings.auto_close_progress {
                self.progress_open = false;
            } else {
                self.progress_text = if out.success {
                    "Compilation finished successfully.".into()
                } else {
                    "Compilation finished with errors.".into()
                };
            }
        }
        if out.success {
            if debug {
                self.launch_debugger(ctx);
            } else if let Some(p) = program {
                self.launch_run(ctx, &p);
            }
        }
    }

    /// Runs the last built executable if present.
    pub(crate) fn run_program(&mut self, ctx: &egui::Context) {
        match self.program().filter(|p| p.is_file()) {
            Some(p) => self.launch_run(ctx, &p),
            None => self.notice = Some("Compile a program first (F9)".into()),
        }
    }

    /// Launches the built program in a terminal.
    pub(crate) fn launch_run(&mut self, ctx: &egui::Context, program: &Path) {
        // Original Dev-C++ only allows one running program at a time.
        self.stop_runner();
        if self.settings.minimize_on_run {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
        match compiler::spawn_run(
            program,
            &self.settings.parameters,
            self.settings.pause_after_run,
        ) {
            Ok(child) => self.runner = Some(child),
            Err(e) => self.notice = Some(e),
        }
    }

    /// Reaps a finished external runner process if it exited.
    pub(crate) fn poll_runner(&mut self) {
        if let Some(child) = &mut self.runner {
            if matches!(child.try_wait(), Ok(Some(_))) {
                self.runner = None;
            }
        }
    }

    /// Terminates the currently running external program.
    pub(crate) fn stop_runner(&mut self) {
        if let Some(mut child) = self.runner.take() {
            compiler::kill_tree(&mut child);
        }
    }

    /// Original actStopExecuteExecute: stop the debugger when one is active,
    /// otherwise stop the running user program.
    pub(crate) fn stop_execution(&mut self) {
        if self.debugger.is_some() {
            self.stop_debugger();
        } else {
            self.stop_runner();
        }
    }

    /// Stops all background activity before leaving the application.
    pub(crate) fn stop_activity(&mut self) {
        if self.job.is_some() {
            self.abort_job();
        }
        self.stop_debugger();
        self.stop_runner();
    }

    /// Saves modified files on the interval chosen in Editor Options > Autosave.
    pub(crate) fn autosave_tick(&mut self) {
        if !self.settings.autosave_enabled {
            self.last_autosave = std::time::Instant::now();
            return;
        }
        let interval = self.settings.autosave_interval.max(1) as u64 * 60;
        if self.last_autosave.elapsed().as_secs() < interval {
            return;
        }
        self.last_autosave = std::time::Instant::now();
        let indices: Vec<usize> = match self.settings.autosave_files {
            0 => std::iter::once(self.active)
                .filter(|&i| i < self.tabs.len())
                .collect(),
            1 => (0..self.tabs.len()).collect(),
            _ => {
                let project_files: Vec<PathBuf> =
                    self.project.as_ref().map(|p| p.files()).unwrap_or_default();
                self.tabs
                    .iter()
                    .enumerate()
                    .filter(|(_, t)| t.path.as_ref().is_some_and(|p| project_files.contains(p)))
                    .map(|(i, _)| i)
                    .collect()
            }
        };
        let naming = self.settings.autosave_naming;
        let (unix, formatted) = editops::timestamps_now();
        for i in indices {
            let Some(tab) = self.tabs.get_mut(i) else {
                continue;
            };
            if !tab.modified() {
                continue;
            }
            let Some(path) = tab.path.clone() else {
                continue;
            };
            let text = tab.text.clone();
            if naming == 0 {
                if std::fs::write(&path, &text).is_ok() {
                    tab.saved = text;
                }
            } else {
                let original = path.file_name().unwrap_or_default().to_string_lossy();
                let name = editops::autosave_name(&original, naming, unix, &formatted);
                let target = path.with_file_name(name);
                let _ = std::fs::write(target, &text);
            }
        }
    }
}
