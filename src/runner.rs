//! Runs the checks: compiles your code together with the lesson's tests, runs them,
//! and turns the output into something the UI can show.
//!
//!  * `Mode::Std` lessons use plain `rustc --test` (fast, offline).
//!  * `Mode::Cargo` lessons use a cached cargo workspace in `~/.rustcourse/ws_<group>`
//!    (needs internet the first time, to download crates).

use crate::lessons::{Lesson, Mode};
use crate::progress::root_dir;
use std::fs;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CheckKind {
    Tests,
    Clippy,
}

impl CheckKind {
    pub fn name(self) -> &'static str {
        match self {
            CheckKind::Tests => "tests",
            CheckKind::Clippy => "clippy",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Passed,
    Failed,
    CompileError,
    /// Something outside your code went wrong (tool missing, no network, timeout...).
    Problem,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TestOutcome {
    pub name: String,
    pub ok: bool,
    pub detail: String,
}

#[derive(Clone, Debug)]
pub struct CheckResult {
    pub lesson_id: String,
    pub kind: CheckKind,
    pub status: Status,
    pub headline: String,
    pub tests: Vec<TestOutcome>,
    pub output: String,
    /// 1-based lines of YOUR code that the compiler complained about.
    pub error_lines: Vec<usize>,
}

fn problem(l: &Lesson, kind: CheckKind, headline: impl Into<String>, output: String) -> CheckResult {
    CheckResult {
        lesson_id: l.id.to_string(),
        kind,
        status: Status::Problem,
        headline: headline.into(),
        tests: vec![],
        output,
        error_lines: vec![],
    }
}

/// User code first (so line numbers match the editor), then the test module.
pub fn compose(code: &str, prelude: &str, tests: &str) -> String {
    format!(
        "{code}\n\n#[cfg(test)]\nmod __course_tests {{\n    #[allow(unused_imports)]\n    use super::*;\n{prelude}\n{tests}\n}}\n"
    )
}

pub fn run(l: &Lesson, code: &str, kind: CheckKind) -> CheckResult {
    match l.mode {
        Mode::Std => run_std(l, code, kind),
        Mode::Cargo(_) => run_cargo(l, code, kind),
    }
}

// ---------------------------------------------------------------- process helpers

/// Runs a command with a timeout. Returns (success, combined stdout+stderr, timed_out).
fn run_cmd(mut cmd: Command, secs: u64) -> Result<(bool, String, bool), String> {
    let program = cmd.get_program().to_string_lossy().to_string();
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).stdin(Stdio::null());
    let mut child = cmd.spawn().map_err(|e| {
        format!("Could not start `{program}`: {e}. Is Rust installed (https://rustup.rs) and on your PATH?")
    })?;
    let mut so = child.stdout.take().ok_or("no stdout")?;
    let mut se = child.stderr.take().ok_or("no stderr")?;
    let t1 = thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = so.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).to_string()
    });
    let t2 = thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = se.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).to_string()
    });

    let start = Instant::now();
    let mut timed_out = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break Some(s),
            Ok(None) => {
                if start.elapsed() > Duration::from_secs(secs) {
                    let _ = child.kill();
                    let _ = child.wait();
                    timed_out = true;
                    break None;
                }
                thread::sleep(Duration::from_millis(30));
            }
            Err(_) => break None,
        }
    };
    let out = t1.join().unwrap_or_default();
    let err = t2.join().unwrap_or_default();
    let ok = status.map(|s| s.success()).unwrap_or(false);
    Ok((ok, format!("{out}{err}"), timed_out))
}

// ---------------------------------------------------------------- parsing

/// Finds `--> path:LINE:COL` markers and keeps lines that belong to the user's code.
pub fn error_lines(output: &str, user_lines: usize) -> Vec<usize> {
    let mut v = Vec::new();
    for line in output.lines() {
        if let Some(pos) = line.find("--> ") {
            let rest = line[pos + 4..].trim();
            let parts: Vec<&str> = rest.rsplitn(3, ':').collect();
            if parts.len() == 3 {
                if let Ok(n) = parts[1].parse::<usize>() {
                    if n >= 1 && n <= user_lines && !v.contains(&n) {
                        v.push(n);
                    }
                }
            }
        }
    }
    v
}

fn failure_detail(out: &str, full_name: &str) -> String {
    let marker = format!("---- {full_name} stdout ----");
    let mut lines = Vec::new();
    let mut inside = false;
    for line in out.lines() {
        if inside {
            if line.starts_with("----") || line.trim() == "failures:" {
                break;
            }
            if line.contains("RUST_BACKTRACE") {
                continue;
            }
            lines.push(line.to_string());
        } else if line.trim() == marker {
            inside = true;
        }
    }
    let mut text = lines.join("\n").trim().to_string();
    if text.contains("not yet implemented") {
        text.push_str("\n=> You haven't replaced a todo!() yet.");
    }
    text
}

pub fn parse_tests(out: &str) -> Vec<TestOutcome> {
    let mut v = Vec::new();
    for line in out.lines() {
        let Some(rest) = line.strip_prefix("test ") else { continue };
        let Some((name, verdict)) = rest.split_once(" ... ") else { continue };
        let verdict = verdict.trim();
        let ok = verdict == "ok";
        let failed = verdict.starts_with("FAILED");
        if ok || failed {
            v.push(TestOutcome {
                name: name.trim().trim_start_matches("__course_tests::").to_string(),
                ok,
                detail: if failed { failure_detail(out, name.trim()) } else { String::new() },
            });
        }
    }
    v.sort_by(|a, b| a.name.cmp(&b.name));
    v
}

fn finish_tests(l: &Lesson, code: &str, compiled: bool, compile_out: &str, run_out: &str) -> CheckResult {
    let user_lines = code.lines().count().max(1);
    if !compiled {
        let lines = error_lines(compile_out, user_lines);
        let note = if lines.is_empty() {
            " (the error is in the test code: your function signatures probably don't match the lesson)"
        } else {
            ""
        };
        return CheckResult {
            lesson_id: l.id.to_string(),
            kind: CheckKind::Tests,
            status: Status::CompileError,
            headline: format!("Compile error{note}. Red line numbers show where."),
            tests: vec![],
            output: compile_out.to_string(),
            error_lines: lines,
        };
    }
    let tests = parse_tests(run_out);
    if tests.is_empty() {
        return problem(l, CheckKind::Tests, "No test results were produced.", run_out.to_string());
    }
    let failed = tests.iter().filter(|t| !t.ok).count();
    let (status, headline) = if failed == 0 {
        (Status::Passed, format!("PASSED: all {} tests pass. Lesson complete!", tests.len()))
    } else {
        (Status::Failed, format!("FAILED: {failed} of {} tests failed.", tests.len()))
    };
    CheckResult {
        lesson_id: l.id.to_string(),
        kind: CheckKind::Tests,
        status,
        headline,
        tests,
        output: run_out.to_string(),
        error_lines: vec![],
    }
}

fn finish_clippy(l: &Lesson, code: &str, ok: bool, out: &str) -> CheckResult {
    let warnings = out
        .lines()
        .filter(|l| l.starts_with("warning:") && !l.contains("generated") && !l.contains("`rustcourse"))
        .count();
    let errors = out.lines().filter(|l| l.starts_with("error")).count();
    let lines = error_lines(out, code.lines().count().max(1));
    let (status, headline) = if errors > 0 || !ok {
        (Status::CompileError, "Clippy could not check this code: fix the compile errors first.".to_string())
    } else if warnings > 0 {
        (Status::Failed, format!("Clippy found {warnings} suggestion(s). Read them below: they teach idiomatic Rust."))
    } else {
        (Status::Passed, "Clippy is happy: no warnings.".to_string())
    };
    CheckResult {
        lesson_id: l.id.to_string(),
        kind: CheckKind::Clippy,
        status,
        headline,
        tests: vec![],
        output: out.to_string(),
        error_lines: lines,
    }
}

// ---------------------------------------------------------------- std mode

fn exe_name() -> &'static str {
    if cfg!(windows) {
        "lesson_test.exe"
    } else {
        "lesson_test"
    }
}

fn run_std(l: &Lesson, code: &str, kind: CheckKind) -> CheckResult {
    let dir: PathBuf = root_dir().join("std").join(l.id);
    if let Err(e) = fs::create_dir_all(&dir) {
        return problem(l, kind, "Could not create a work folder.", e.to_string());
    }
    match kind {
        CheckKind::Tests => {
            let src = dir.join("lesson.rs");
            let exe = dir.join(exe_name());
            let _ = fs::remove_file(&exe);
            if let Err(e) = fs::write(&src, compose(code, "", l.tests)) {
                return problem(l, kind, "Could not write the source file.", e.to_string());
            }
            let mut c = Command::new("rustc");
            c.args(["--edition", "2021", "--test", "-A", "warnings", "--color", "never"])
                .arg(&src)
                .arg("-o")
                .arg(&exe)
                .current_dir(&dir);
            let (ok, compile_out, timed_out) = match run_cmd(c, 120) {
                Ok(r) => r,
                Err(e) => return problem(l, kind, e, String::new()),
            };
            if timed_out {
                return problem(l, kind, "Compilation timed out.", compile_out);
            }
            if !ok {
                return finish_tests(l, code, false, &compile_out, "");
            }
            let mut r = Command::new(&exe);
            r.arg("--test-threads=1").current_dir(&dir);
            match run_cmd(r, 15) {
                Ok((_, out, false)) => finish_tests(l, code, true, &compile_out, &out),
                Ok((_, out, true)) => problem(
                    l,
                    kind,
                    "Timed out after 15s. Is there an infinite loop?",
                    out,
                ),
                Err(e) => problem(l, kind, e, String::new()),
            }
        }
        CheckKind::Clippy => {
            let src = dir.join("clippy_input.rs");
            if let Err(e) = fs::write(&src, code) {
                return problem(l, kind, "Could not write the source file.", e.to_string());
            }
            let mut c = Command::new("clippy-driver");
            c.args(["--edition", "2021", "--crate-type", "lib", "--emit=metadata", "--color", "never"])
                .args(["-A", "dead_code", "-A", "unused"])
                .arg("--out-dir")
                .arg(&dir)
                .arg(&src)
                .current_dir(&dir);
            match run_cmd(c, 60) {
                Ok((ok, out, false)) => finish_clippy(l, code, ok, &out),
                Ok((_, out, true)) => problem(l, kind, "Clippy timed out.", out),
                Err(_) => problem(
                    l,
                    kind,
                    "clippy-driver was not found. Install it with: rustup component add clippy",
                    String::new(),
                ),
            }
        }
    }
}

// ---------------------------------------------------------------- cargo mode

fn run_cargo(l: &Lesson, code: &str, kind: CheckKind) -> CheckResult {
    let Mode::Cargo(group) = l.mode else { unreachable!() };
    let ws = root_dir().join(format!("ws_{}", group.name()));
    if let Err(e) = fs::create_dir_all(ws.join("src")) {
        return problem(l, kind, "Could not create the cargo workspace.", e.to_string());
    }
    let manifest = ws.join("Cargo.toml");
    if fs::read_to_string(&manifest).ok().as_deref() != Some(group.manifest()) {
        if let Err(e) = fs::write(&manifest, group.manifest()) {
            return problem(l, kind, "Could not write Cargo.toml.", e.to_string());
        }
    }
    if let Err(e) = fs::write(ws.join("src").join("lib.rs"), compose(code, group.prelude(), l.tests)) {
        return problem(l, kind, "Could not write src/lib.rs.", e.to_string());
    }

    let mut c = Command::new("cargo");
    match kind {
        CheckKind::Tests => {
            c.args(["test", "--color", "never"]).env("RUSTFLAGS", "-A warnings");
        }
        CheckKind::Clippy => {
            c.args(["clippy", "--color", "never"]);
        }
    }
    c.env("CARGO_TERM_PROGRESS_WHEN", "never").current_dir(&ws);

    let (ok, out, timed_out) = match run_cmd(c, 900) {
        Ok(r) => r,
        Err(e) => return problem(l, kind, e, String::new()),
    };
    if timed_out {
        return problem(l, kind, "Timed out (15 min). Try again: cargo caches what it already built.", out);
    }
    let lower = out.to_lowercase();
    let network = lower.contains("could not resolve host")
        || lower.contains("failed to download")
        || lower.contains("failed to get")
        || lower.contains("unable to update registry")
        || lower.contains("network failure");
    if network && !lower.contains("compiling") {
        return problem(
            l,
            kind,
            "Could not download crates. This stage needs internet on its first run.",
            out,
        );
    }
    match kind {
        CheckKind::Tests => {
            let compiled = !out.contains("error: could not compile") && !out.contains("error[E");
            if compiled {
                finish_tests(l, code, true, "", &out)
            } else {
                finish_tests(l, code, false, &out, "")
            }
        }
        CheckKind::Clippy => finish_clippy(l, code, ok, &out),
    }
}

// ---------------------------------------------------------------- rustfmt

pub fn format_code(code: &str) -> Result<String, String> {
    let mut child = Command::new("rustfmt")
        .args(["--edition", "2021"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("rustfmt not found ({e}). Install: rustup component add rustfmt"))?;
    let mut stdin = child.stdin.take().ok_or("no stdin")?;
    let data = code.to_string();
    let writer = thread::spawn(move || {
        let _ = stdin.write_all(data.as_bytes());
    });
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    let _ = writer.join();
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    } else {
        let err = String::from_utf8_lossy(&out.stderr);
        Err(format!(
            "rustfmt could not format this (syntax error?): {}",
            err.lines().next().unwrap_or("")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "running 3 tests\n\
test __course_tests::l1_a ... ok\n\
test __course_tests::l1_b ... FAILED\n\
test __course_tests::l1_c ... ok\n\
\n\
failures:\n\
\n\
---- __course_tests::l1_b stdout ----\n\
thread 'x' panicked at lesson.rs:9:5:\n\
not yet implemented\n\
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n\
\n\
failures:\n\
    __course_tests::l1_b\n";

    #[test]
    fn parses_test_lines() {
        let t = parse_tests(SAMPLE);
        assert_eq!(t.len(), 3);
        assert!(t[0].ok && t[0].name == "l1_a");
        assert!(!t[1].ok);
        assert!(t[1].detail.contains("haven't replaced a todo!()"));
        assert!(!t[1].detail.contains("RUST_BACKTRACE"));
    }

    #[test]
    fn extracts_error_lines_for_user_code_only() {
        let out = "error[E0308]: mismatched types\n --> lesson.rs:7:5\n  |\nerror: x\n --> lesson.rs:99:1\n --> /tmp/a b/lesson.rs:3:9\n";
        assert_eq!(error_lines(out, 20), vec![7, 3]);
    }

    #[test]
    fn compose_puts_user_code_first() {
        let s = compose("fn a() {}", "", "#[test] fn t() {}");
        assert!(s.starts_with("fn a() {}"));
        assert!(s.contains("mod __course_tests"));
    }

    #[test]
    fn run_cmd_reports_missing_program_and_timeouts() {
        let err = run_cmd(Command::new("definitely-not-a-real-program-xyz"), 1).unwrap_err();
        assert!(err.contains("Could not start"));
        if cfg!(unix) {
            let mut c = Command::new("sleep");
            c.arg("5");
            let (_, _, timed_out) = run_cmd(c, 1).unwrap();
            assert!(timed_out);
        }
    }
}
