//! Talks to gdb through its machine interface (MI).
use crate::compiler;
use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::os::fd::FromRawFd;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Data structure for Debugger.
pub struct Debugger {
    child: Option<Child>,
    terminal: Option<Child>,
    temp: Option<PathBuf>,
    input: Box<dyn Write + Send>,
    lines: Receiver<String>,
    pub running: bool,
}

/// Enumeration for Event.
pub enum Event {
    Stopped { file: PathBuf, line: usize },
    Locals(Vec<(String, String)>),
    Value(String),
    Text(String),
    Exited(String),
}

/// Reads the C string that follows `key="` and removes the escapes.
fn field(record: &str, key: &str) -> Option<String> {
    let start = record.find(&format!("{key}=\""))? + key.len() + 2;
    Some(unquote(&record[start..]).0)
}

fn unquote(s: &str) -> (String, usize) {
    let mut bytes = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() && b[i] != b'"' {
        if b[i] == b'\\' && i + 1 < b.len() {
            i += 1;
            if (b'0'..=b'7').contains(&b[i]) && i + 2 < b.len() {
                bytes.push(u8::from_str_radix(&s[i..i + 3], 8).unwrap_or(b'?'));
                i += 3;
                continue;
            }
            bytes.push(match b[i] {
                b'n' => b'\n',
                b't' => b'\t',
                c => c,
            });
        } else {
            bytes.push(b[i]);
        }
        i += 1;
    }
    (String::from_utf8_lossy(&bytes).into_owned(), i)
}

/// `^done,variables=[{name="x",value="5"},...]`
fn locals(record: &str) -> Vec<(String, String)> {
    record
        .split("{name=\"")
        .skip(1)
        .map(|part| {
            let (name, end) = unquote(part);
            let value = field(&part[end..], "value").unwrap_or_default();
            (name, value)
        })
        .collect()
}

/// Parses project text into a project structure.
pub fn parse(line: &str) -> Option<Event> {
    if line.starts_with("*stopped") {
        let reason = field(line, "reason").unwrap_or_default();
        if reason.starts_with("exited") {
            return Some(Event::Exited(format!("Program finished ({reason})")));
        }
        return Some(
            match (
                field(line, "fullname"),
                field(line, "line").and_then(|l| l.parse().ok()),
            ) {
                (Some(f), Some(line)) => Event::Stopped {
                    file: f.into(),
                    line,
                },
                _ => Event::Text(format!("Stopped outside your source code ({reason})")),
            },
        );
    }
    if line.starts_with("^done,variables=") {
        Some(Event::Locals(locals(line)))
    } else if line.starts_with("^done,value=") {
        field(line, "value").map(Event::Value)
    } else if line.starts_with("^error") {
        field(line, "msg").map(Event::Text)
    } else {
        line.strip_prefix("~\"")
            .map(|s| Event::Text(unquote(s).0.trim_end().to_string()))
    }
}

/// Quotes a string as a gdb MI argument.
pub fn quote(s: &str) -> String {
    format!(
        "\"{}\"",
        s.replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', " ")
    )
}

fn fifo_writer(path: &Path) -> Result<File, String> {
    use std::os::unix::ffi::OsStrExt;
    let c = std::ffi::CString::new(path.as_os_str().as_bytes())
        .map_err(|_| "Invalid FIFO path".to_string())?;
    let deadline = Instant::now() + Duration::from_secs(4);
    loop {
        let fd = unsafe { libc::open(c.as_ptr(), libc::O_WRONLY | libc::O_NONBLOCK) };
        if fd >= 0 {
            let flags = unsafe { libc::fcntl(fd, libc::F_GETFL) };
            if flags >= 0 {
                unsafe { libc::fcntl(fd, libc::F_SETFL, flags & !libc::O_NONBLOCK) };
            }
            return Ok(unsafe { File::from_raw_fd(fd) });
        }
        if Instant::now() >= deadline {
            return Err("The terminal did not open the debugger input.".into());
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn display_available() -> bool {
    std::env::var_os("DISPLAY").is_some() || std::env::var_os("WAYLAND_DISPLAY").is_some()
}

static GDB_COUNTER: AtomicUsize = AtomicUsize::new(0);

impl Debugger {
    /// Starts a gdb debugger process for a program.
    pub fn start(
        gdb: &str,
        program: &Path,
        parameters: &str,
        breakpoints: &[(PathBuf, usize)],
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Result<Self, String> {
        let wake: Arc<dyn Fn() + Send + Sync> = Arc::new(wake);
        let gdb = if gdb.trim().is_empty() {
            "gdb"
        } else {
            gdb.trim()
        };
        let mut started = if display_available() && can_run(gdb) {
            Self::start_in_terminal(gdb, program, wake.clone()).ok()
        } else {
            None
        };
        if started.is_none() {
            started = Some(Self::start_direct(gdb, program, wake)?);
        }
        let mut d = started.expect("debugger started");
        for (file, line) in breakpoints {
            d.send(&format!(
                "-break-insert -f {}",
                quote(&format!("{}:{line}", file.display()))
            ));
        }
        if !parameters.is_empty() {
            d.send(&format!(
                "-exec-arguments {}",
                parameters.replace('\n', " ")
            ));
        }
        d.send("-exec-run");
        Ok(d)
    }

    fn start_direct(
        gdb: &str,
        program: &Path,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<Self, String> {
        // -nx: never load a .gdbinit found beside the program
        let mut child = Command::new(gdb)
            .args(["-q", "-nx", "--interpreter=mi2"])
            .arg(program)
            .current_dir(program.parent().unwrap_or(Path::new(".")))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn()
            .map_err(|e| format!("Cannot start gdb: {e}. Install it with: sudo pacman -S gdb"))?;
        let input = child.stdin.take().expect("piped");
        let output = child.stdout.take().expect("piped");
        let (send, lines) = channel();
        std::thread::spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                if send.send(line).is_err() {
                    break;
                }
                wake();
            }
            wake();
        });
        Ok(Debugger {
            child: Some(child),
            terminal: None,
            temp: None,
            input: Box::new(input),
            lines,
            running: true,
        })
    }

    /// Runs gdb inside a terminal window so the debugged program owns that
    /// terminal without GDB having to steal it from another session (which
    /// fails with EPERM and breaks stdin/stdout for the debuggee).
    fn start_in_terminal(
        gdb: &str,
        program: &Path,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<Self, String> {
        let n = GDB_COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("devcpp-gdb-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir)
            .map_err(|e| format!("Cannot create debugger temp folder: {e}"))?;
        let input_path = dir.join("in");
        let output_path = dir.join("out");
        let tty_path = dir.join("tty");
        let ready_path = dir.join("ready");
        let status = Command::new("mkfifo")
            .args([&input_path, &output_path])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        if !status.is_ok_and(|s| s.success()) {
            let _ = std::fs::remove_dir_all(&dir);
            return Err("Cannot create debugger pipes (mkfifo failed).".into());
        }
        let script = r#"dir="$1"; program="$2"; gdb="$3"
tty > "$dir/tty.part" && mv "$dir/tty.part" "$dir/tty"
"$gdb" -q -nx --interpreter=mi2 "$program" < "$dir/in" > "$dir/out" 2>/dev/null &
echo $! > "$dir/pid"
touch "$dir/ready"
exec 9>"$dir/out"
wait $!"#;
        let args = [
            dir.as_os_str(),
            program.as_os_str(),
            std::ffi::OsStr::new(gdb),
        ];
        let mut terminal = match compiler::terminal_child(script, &args) {
            Ok(child) => child,
            Err(e) => {
                let _ = std::fs::remove_dir_all(&dir);
                return Err(e);
            }
        };
        let deadline = Instant::now() + Duration::from_secs(5);
        while !(ready_path.is_file() && tty_path.is_file()) && Instant::now() < deadline {
            if let Ok(Some(_)) = terminal.try_wait() {
                break;
            }
            std::thread::sleep(Duration::from_millis(30));
        }
        if !(ready_path.is_file() && tty_path.is_file()) {
            // A freshly closed terminal may still be tearing down.
            std::thread::sleep(Duration::from_millis(120));
        }
        if !(ready_path.is_file() && tty_path.is_file()) {
            let _ = terminal.kill();
            let _ = terminal.wait();
            let _ = std::fs::remove_dir_all(&dir);
            return Err("The terminal did not start the debugger in time.".into());
        }
        let tty = std::fs::read_to_string(&tty_path)
            .map_err(|e| e.to_string())?
            .trim()
            .to_string();
        let input = fifo_writer(&input_path).inspect_err(|_| {
            let _ = terminal.kill();
            let _ = terminal.wait();
            let _ = std::fs::remove_dir_all(&dir);
        })?;
        // gdb and the terminal shell both open the output FIFO for writing;
        // this blocks until one of them connects, so the reader never sees a
        // premature EOF.
        let output = File::open(&output_path)
            .map_err(|e| e.to_string())
            .inspect_err(|_| {
                let _ = terminal.kill();
                let _ = terminal.wait();
                let _ = std::fs::remove_dir_all(&dir);
            })?;
        if tty.is_empty() {
            let _ = terminal.kill();
            let _ = terminal.wait();
            let _ = std::fs::remove_dir_all(&dir);
            return Err("The terminal did not report its TTY.".into());
        }
        let (send, lines) = channel();
        std::thread::spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                if send.send(line).is_err() {
                    break;
                }
                wake();
            }
            wake();
        });
        let mut d = Debugger {
            child: None,
            terminal: Some(terminal),
            temp: Some(dir),
            input: Box::new(input),
            lines,
            running: true,
        };
        d.send(&format!("-inferior-tty-set {tty}"));
        Ok(d)
    }

    /// Sends a command to the debugger process.
    pub fn send(&mut self, command: &str) {
        if command.starts_with("-exec") {
            self.running = true;
        }
        let _ = writeln!(self.input, "{command}");
        let _ = self.input.flush();
    }

    /// Drains queued debugger events.
    pub fn events(&mut self) -> Vec<Event> {
        let mut events: Vec<Event> = self.lines.try_iter().filter_map(|l| parse(&l)).collect();
        for e in &events {
            if matches!(e, Event::Stopped { .. }) {
                self.running = false;
            }
        }
        if let Some(child) = &mut self.child {
            if matches!(child.try_wait(), Ok(Some(_))) {
                events.push(Event::Exited("The debugger stopped".into()));
            }
        }
        events
    }
}

fn can_run(gdb: &str) -> bool {
    Command::new(gdb)
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

impl Drop for Debugger {
    fn drop(&mut self) {
        // Ask gdb to quit, then take down the whole process group: gdb and the
        // debuggee (or the terminal, shell, gdb and debuggee) are all in the
        // group led by the spawned child, so no inferior is left behind.
        let _ = writeln!(self.input, "-gdb-exit");
        let _ = self.input.flush();
        if let Some(mut child) = self.child.take() {
            compiler::kill_tree(&mut child);
        }
        if let Some(mut terminal) = self.terminal.take() {
            compiler::kill_tree(&mut terminal);
        }
        if let Some(dir) = self.temp.take() {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_gdb_records() {
        let e = parse(
            r#"*stopped,reason="breakpoint-hit",frame={func="main",fullname="/a b/m.cpp",line="6"}"#,
        );
        assert!(matches!(e, Some(Event::Stopped { line: 6, .. })));
        let v = locals(r#"^done,variables=[{name="x",value="5"},{name="s",value="\"hi\""}]"#);
        assert_eq!(
            v,
            [
                ("x".to_string(), "5".to_string()),
                ("s".to_string(), "\"hi\"".to_string())
            ]
        );
    }
}

#[cfg(test)]
mod live {
    use super::*;

    /// Runs a real gdb session: stop on a breakpoint, read a local, step, finish.
    #[test]
    fn debugs_a_program() {
        let d = std::env::temp_dir().join(format!("devcpp-gdb-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let src = d.join("a.cpp");
        std::fs::write(
            &src,
            "int main() {\n    int x = 41;\n    x++;\n    return 0;\n}\n",
        )
        .unwrap();
        assert!(Command::new("g++")
            .arg("-g3")
            .arg(&src)
            .arg("-o")
            .arg(d.join("a"))
            .status()
            .unwrap()
            .success());
        let mut g = Debugger::start("gdb", &d.join("a"), "", &[(src, 3)], || {}).unwrap();
        let mut seen = Vec::new();
        let mut stops = 0;
        for _ in 0..200 {
            for e in g.events() {
                match e {
                    Event::Stopped { line, .. } => {
                        seen.push(format!("line {line}"));
                        stops += 1;
                        g.send("-stack-list-variables --all-values");
                    }
                    Event::Locals(l) => {
                        seen.push(format!("x={}", l[0].1));
                        g.send(if stops == 1 {
                            "-exec-next"
                        } else {
                            "-exec-continue"
                        });
                    }
                    Event::Exited(_) => seen.push("done".into()),
                    _ => {}
                }
            }
            if seen.last().is_some_and(|s| s == "done") {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        std::fs::remove_dir_all(d).unwrap();
        assert_eq!(&seen[..5], ["line 3", "x=41", "line 4", "x=42", "done"]);
    }
}
