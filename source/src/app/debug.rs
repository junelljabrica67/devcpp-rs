//! GDB debugger integration and stepping.

use super::*;
use crate::debugger::quote;

impl App {
    /// Starts a gdb session for the built program.
    pub(crate) fn launch_debugger(&mut self, ctx: &egui::Context) {
        let Some(program) = self.program() else {
            return;
        };
        let breakpoints: Vec<(PathBuf, usize)> = self
            .tabs
            .iter()
            .filter_map(|t| t.path.as_ref().map(|p| (p, &t.breakpoints)))
            .flat_map(|(p, lines)| lines.iter().map(|&l| (p.clone(), l)))
            .collect();
        let ctx = ctx.clone();
        match Debugger::start(
            &self.settings.active().gdb_program,
            &program,
            &self.settings.parameters,
            &breakpoints,
            move || ctx.request_repaint(),
        ) {
            Ok(d) => {
                self.debugger = Some(d);
                self.pane = Pane::Debug;
                self.debug_log = if breakpoints.is_empty() {
                    "No breakpoints set: click a line number or press F4.\n".into()
                } else {
                    String::new()
                };
            }
            Err(e) => self.notice = Some(e),
        }
    }

    /// Toggles a breakpoint on the given zero-based editor line.
    pub(crate) fn toggle_breakpoint(&mut self, line: usize) {
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        let added = tab.breakpoints.insert(line);
        if !added {
            tab.breakpoints.remove(&line);
        }
        if let (Some(d), Some(path)) = (&mut self.debugger, &tab.path) {
            if !d.running {
                if added {
                    d.send(&format!(
                        "-break-insert -f {}",
                        quote(&format!("{}:{line}", path.display()))
                    ));
                } else {
                    let file = path.display().to_string();
                    d.send(&format!(
                        "-interpreter-exec console {}",
                        quote(&format!("clear {file}:{line}"))
                    ));
                }
            }
        }
    }

    /// Queries current variable values from the debugger.
    pub(crate) fn ask_watches(&mut self) {
        let Some(d) = &mut self.debugger else { return };
        self.pending_watch.clear();
        for (i, (expression, value)) in self.watches.iter_mut().enumerate() {
            *value = "?".into();
            d.send(&format!("-data-evaluate-expression {}", quote(expression)));
            self.pending_watch.push_back(i);
        }
    }

    /// Reads debugger events and updates debug state.
    pub(crate) fn poll_debugger(&mut self) {
        let Some(events) = self.debugger.as_mut().map(Debugger::events) else {
            return;
        };
        for event in events {
            match event {
                Event::Stopped { file, line } => {
                    self.debug_line = Some((file.clone(), line));
                    if file.is_file() {
                        self.open(file);
                        self.goto = Some((line, 1, 0));
                    }
                    if let Some(d) = &mut self.debugger {
                        d.send("-stack-list-variables --all-values");
                    }
                    self.ask_watches();
                }
                Event::Locals(l) => self.locals = l,
                Event::Value(v) => {
                    if let Some(w) = self
                        .pending_watch
                        .pop_front()
                        .and_then(|i| self.watches.get_mut(i))
                    {
                        w.1 = v;
                    }
                }
                Event::Text(t) => {
                    // a failed watch answers with an error instead of a value
                    if t.starts_with("No symbol") {
                        self.pending_watch.pop_front();
                    }
                    self.debug_log.push_str(&t);
                    self.debug_log.push('\n');
                }
                Event::Exited(t) => {
                    self.debug_log.push_str(&t);
                    self.stop_debugger();
                    break;
                }
            }
        }
    }

    /// Terminates the active gdb process.
    pub(crate) fn stop_debugger(&mut self) {
        self.debugger = None;
        self.debug_line = None;
        self.locals.clear();
    }

    /// Sends a stepping command to the debugger.
    pub(crate) fn step(&mut self, command: &str) {
        if let Some(d) = self.debugger.as_mut().filter(|d| !d.running) {
            self.debug_line = None;
            d.send(command);
        }
    }
}
