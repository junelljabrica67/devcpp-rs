//! Tests for parsing, building and cancelling.

use super::*;

#[test]
fn aborting_a_sleeping_build_kills_the_compiler_child() {
    let d = std::env::temp_dir().join(format!("devcpp-cancel-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let src = d.join("slow.cpp");
    std::fs::write(&src, "int main() { return 0; }\n").unwrap();
    let cancel = std::sync::Arc::new(AtomicBool::new(false));
    let flag = cancel.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(150));
        flag.store(true, Ordering::Relaxed);
    });
    // Use a wrapper that sleeps before running g++, simulating a long build.
    let wrapper = d.join("slow-gxx");
    std::fs::write(&wrapper, "#!/bin/sh\nsleep 30\n").unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&wrapper, std::fs::Permissions::from_mode(0o755)).unwrap();
    let started = std::time::Instant::now();
    let out = build_cancellable(
        &Build {
            sources: vec![src],
            output: d.join("slow"),
            kind: Kind::Executable,
            cflags: vec![],
            cxxflags: vec![],
            ldflags: vec![],
            syntax_only: false,
            gcc: wrapper.display().to_string(),
            gxx: wrapper.display().to_string(),
            bin_dirs: vec![],
        },
        &cancel,
    );
    assert!(out.cancelled);
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "cancellation must stop the compiler promptly"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn reads_error_lines() {
    let m = parse_message("/tmp/a.cpp:7:44: error: expected ';' before 'return'").unwrap();
    assert_eq!((m.line, m.col, m.span), (7, 44, 1));
    assert_eq!(m.severity, Severity::Error);
    assert_eq!(m.text, "expected ';' before 'return'");
    let w = parse_message("/tmp/a.cpp:2:5: warning: unused variable 'x'").unwrap();
    assert_eq!(w.severity, Severity::Warning);
    assert!(parse_message("/tmp/a.cpp: In function 'int main()':").is_none());
}

#[test]
fn reads_caret_spans_and_severity() {
    let output = "/tmp/a.cpp:7:5: error: 'x' was not declared in this scope\n    7 |     x = 1;\n      |     ^\n";
    let lines: Vec<&str> = output.lines().collect();
    let m = parse_message(lines[0]).unwrap();
    assert_eq!(caret_span(&lines, 0), 1);
    let range = "/tmp/a.cpp:3:9: error: invalid conversion\n    3 | int x = foo(1);\n      |         ^~~~\n";
    let lines: Vec<&str> = range.lines().collect();
    assert_eq!(caret_span(&lines, 0), 4);
    let n = parse_message("/tmp/a.cpp:9:5: note: declared here").unwrap();
    assert_eq!(n.severity, Severity::Note);
    assert!(parse_message("/tmp/a.cpp:3:9: error: invalid conversion").is_some());
    let _ = m.text;
}

#[test]
fn output_never_overwrites_the_source() {
    assert_eq!(target(Path::new("/a/b.cpp")), Path::new("/a/b"));
    assert_eq!(target(Path::new("/a/b")), Path::new("/a/b.out"));
}

#[test]
fn builds_a_mixed_c_and_cpp_project() {
    let d = std::env::temp_dir().join(format!("devcpp-test-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("a.c"), "int two(void) { return 2; }").unwrap();
    std::fs::write(
        d.join("m.cpp"),
        "extern \"C\" int two(); int main() { return two() - 2; }",
    )
    .unwrap();
    let out = build(&Build {
        sources: vec![d.join("m.cpp"), d.join("a.c")],
        output: d.join("p"),
        kind: Kind::Executable,
        cflags: vec![],
        cxxflags: vec![],
        ldflags: vec![],
        syntax_only: false,
        gcc: "gcc".into(),
        gxx: "g++".into(),
        bin_dirs: vec![],
    });
    assert!(out.success, "{}", out.log);
    assert!(Command::new(d.join("p")).status().unwrap().success());
    std::fs::remove_dir_all(d).unwrap();
}
