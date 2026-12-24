//! Starting programs in a terminal and killing process trees.

use super::*;

pub(super) const TERMINALS: [(&str, &str); 7] = [
    ("konsole", "-e"),
    ("gnome-terminal", "--"),
    ("xfce4-terminal", "-x"),
    ("kitty", "--"),
    ("alacritty", "-e"),
    ("x-terminal-emulator", "-e"),
    ("xterm", "-e"),
];

/// Spawns `bash -c script devcpp-run args...` in the first terminal found.
/// The terminal gets its own process group so stopping it also terminates the
/// shell, debuggee or user program it launched.
pub fn terminal_child(
    script: &str,
    args: &[&std::ffi::OsStr],
) -> Result<std::process::Child, String> {
    for (program, flag) in TERMINALS {
        let started = Command::new(program)
            .args([flag, "bash", "-c", script, "devcpp-run"])
            .args(args)
            .process_group(0)
            .spawn();
        if let Ok(child) = started {
            return Ok(child);
        }
    }
    Err("No terminal program found. Please install xterm.".into())
}

/// Kills a process started with its own process group and all descendants.
pub fn kill_tree(child: &mut std::process::Child) {
    let pid = child.id() as i32;
    if pid > 0 {
        unsafe {
            libc::kill(-pid, libc::SIGKILL);
        }
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// Runs `bash -c script devcpp-run args...` in the first terminal found.
#[allow(dead_code)]
pub fn terminal(script: &str, args: &[&std::ffi::OsStr]) -> Result<(), String> {
    let mut child = terminal_child(script, args)?;
    std::thread::spawn(move || child.wait());
    Ok(())
}

/// Spawns the program in a terminal so it can be stopped and reaped.
pub fn spawn_run(
    program: &Path,
    parameters: &str,
    pause: bool,
) -> Result<std::process::Child, String> {
    const PAUSE: &str = r#"cd "$(dirname "$1")"; "$1" $2; c=$?; echo; echo "--------------------------------"; echo "Process exited with return value $c"; printf "Press Enter to continue . . ."; read x"#;
    const NOPAUSE: &str = r#"cd "$(dirname "$1")"; "$1" $2; c=$?; echo; echo "--------------------------------"; echo "Process exited with return value $c""#;
    terminal_child(
        if pause { PAUSE } else { NOPAUSE },
        &[program.as_os_str(), parameters.as_ref()],
    )
}

/// Opens the program in a terminal; `pause` waits for Enter, like Dev-C++ does.
pub fn run_with_pause(program: &Path, parameters: &str, pause: bool) -> Result<(), String> {
    let mut child = spawn_run(program, parameters, pause)?;
    std::thread::spawn(move || child.wait());
    Ok(())
}

/// Opens the program in a terminal that waits for Enter, like Dev-C++ does.
#[allow(dead_code)]
pub fn run(program: &Path, parameters: &str) -> Result<(), String> {
    run_with_pause(program, parameters, true)
}
