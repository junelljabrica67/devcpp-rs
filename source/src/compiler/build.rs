//! Running gcc/g++ for single files and projects.

use super::*;

/// Returns the installed GCC major version text.
pub fn version() -> String {
    Command::new("g++")
        .arg("-dumpfullversion")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "(not found)".into())
}

pub(super) fn is_c(p: &Path) -> bool {
    p.extension().is_some_and(|e| e == "c")
}

/// Runs one tool and collects its messages. Returns true on success.
/// The child is polled so an in-progress build can be aborted, killing the
/// compiler process instead of leaving it running after the IDE closes.
pub(super) fn step(cmd: &mut Command, out: &mut Outcome, cancel: &AtomicBool) -> bool {
    out.log.push_str(&format!("{cmd:?}\n"));
    if cancel.load(Ordering::Relaxed) {
        out.cancelled = true;
        return false;
    }
    cmd.process_group(0);
    let mut child = match cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            out.log
                .push_str(&format!("Cannot start {:?}: {e}\n", cmd.get_program()));
            return false;
        }
    };
    let mut stdout = child.stdout.take();
    let mut stderr = child.stderr.take();
    let stdout_reader = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(pipe) = &mut stdout {
            let _ = pipe.read_to_end(&mut bytes);
        }
        bytes
    });
    let stderr_reader = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(pipe) = &mut stderr {
            let _ = pipe.read_to_end(&mut bytes);
        }
        bytes
    });
    let status = loop {
        if cancel.load(Ordering::Relaxed) {
            kill_tree(&mut child);
            out.cancelled = true;
            break None;
        }
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) => std::thread::sleep(Duration::from_millis(15)),
            Err(e) => {
                out.log
                    .push_str(&format!("Cannot wait for {:?}: {e}\n", cmd.get_program()));
                kill_tree(&mut child);
                break None;
            }
        }
    };
    let _stdout = stdout_reader.join().unwrap_or_default();
    let stderr = stderr_reader.join().unwrap_or_default();
    let Some(status) = status else {
        return false;
    };
    let text = String::from_utf8_lossy(&stderr);
    let lines: Vec<&str> = text.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        if let Some(mut message) = parse_message(line) {
            message.span = caret_span(&lines, i);
            if message.file.is_relative() {
                if let Ok(cwd) = std::env::current_dir() {
                    message.file = cwd.join(&message.file);
                }
            }
            out.messages.push(message);
        }
    }
    out.log.push_str(&text);
    status.success()
}

pub(super) fn apply_bin_dirs(cmd: &mut Command, b: &Build) {
    if b.bin_dirs.is_empty() {
        return;
    }
    let mut paths = b.bin_dirs.clone();
    if let Some(old) = std::env::var_os("PATH") {
        paths.push(old.to_string_lossy().into_owned());
    }
    cmd.env("PATH", paths.join(":"));
}

pub(super) fn compiler_for(b: &Build, source: &Path) -> Command {
    let mut cmd = Command::new(if is_c(source) { &b.gcc } else { &b.gxx });
    cmd.arg("-fdiagnostics-color=never");
    cmd.args(if is_c(source) { &b.cflags } else { &b.cxxflags });
    if b.kind == Kind::SharedLib {
        cmd.arg("-fPIC");
    }
    apply_bin_dirs(&mut cmd, b);
    cmd
}

/// Counter giving each concurrent build its own temporary object directory.
static BUILD_SEQ: AtomicUsize = AtomicUsize::new(0);

/// Compiles the given build description and returns an outcome.
#[allow(dead_code)]
pub fn build(b: &Build) -> Outcome {
    let cancel = AtomicBool::new(false);
    build_cancellable(b, &cancel)
}

/// Implements build cancellable.
pub fn build_cancellable(b: &Build, cancel: &AtomicBool) -> Outcome {
    let mut out = Outcome {
        log: String::new(),
        messages: Vec::new(),
        success: true,
        cancelled: false,
    };
    let mut objects = Vec::new();
    let build_seq = BUILD_SEQ.fetch_add(1, Ordering::Relaxed);
    let temp = std::env::temp_dir().join(format!("devcpp-obj-{}-{build_seq}", std::process::id()));
    if b.sources.is_empty() {
        out.log.push_str("Nothing to compile\n");
        out.success = false;
    } else if !b.syntax_only {
        if let Err(e) = std::fs::create_dir_all(&temp) {
            out.log
                .push_str(&format!("Cannot create {}: {e}\n", temp.display()));
            out.success = false;
        }
    }
    for (i, source) in b.sources.iter().enumerate() {
        if !out.success {
            break;
        }
        let mut cmd = compiler_for(b, source);
        cmd.arg(source);
        if b.syntax_only {
            cmd.arg("-fsyntax-only");
        } else {
            let object = temp.join(format!("{i}.o"));
            cmd.arg("-c").arg("-o").arg(&object);
            objects.push(object);
        }
        out.success = step(&mut cmd, &mut out, cancel);
    }
    if cancel.load(Ordering::Relaxed) {
        out.cancelled = true;
        out.success = false;
    }
    if out.success && !b.syntax_only {
        let mut cmd = if b.kind == Kind::StaticLib {
            let _ = std::fs::remove_file(&b.output);
            let mut c = Command::new("ar");
            c.arg("rcs").arg(&b.output).args(&objects);
            c
        } else {
            let all_c = b.sources.iter().all(|s| is_c(s));
            let mut c = Command::new(if all_c { &b.gcc } else { &b.gxx });
            if b.kind == Kind::SharedLib {
                c.arg("-shared");
            }
            c.args(&objects).arg("-o").arg(&b.output).args(&b.ldflags);
            if all_c {
                c.arg("-lm");
            }
            apply_bin_dirs(&mut c, b);
            c
        };
        out.success = step(&mut cmd, &mut out, cancel);
    }
    for object in objects {
        let _ = std::fs::remove_file(object);
    }
    let _ = std::fs::remove_dir(temp);
    out.log.push_str(if out.cancelled {
        "Compilation aborted"
    } else if out.success {
        "Compilation succeeded"
    } else {
        "Compilation failed"
    });
    out
}
