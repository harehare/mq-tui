use std::io::Write;
use std::process::{Command, Output, Stdio};

const FIXTURE: &str = "tests/fixtures/invalid_utf8.md";

fn command() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mq-tui"));
    command.current_dir(env!("CARGO_MANIFEST_DIR"));
    command
}

/// stderr with miette's line wrapping and gutter removed.
fn error_text(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr)
        .split_whitespace()
        .filter(|word| *word != "│")
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn test_invalid_utf8_file_is_reported_with_path() {
    let output = command().arg(FIXTURE).output().unwrap();
    let error = error_text(&output);

    assert!(!output.status.success());
    assert!(error.contains(FIXTURE), "{error}");
    assert!(error.contains("not valid UTF-8"), "{error}");
    assert!(error.contains("offset 9"), "{error}");
}

#[test]
fn test_invalid_utf8_stdin_is_reported() {
    let mut child = command()
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(&std::fs::read(FIXTURE).unwrap())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    let error = error_text(&output);

    assert!(!output.status.success());
    assert!(error.contains("stdin is not valid UTF-8"), "{error}");
}

#[test]
fn test_missing_file_is_reported_with_path() {
    let output = command().arg("no-such-file.md").output().unwrap();
    let error = error_text(&output);

    assert!(!output.status.success());
    assert!(error.contains("no-such-file.md"), "{error}");
}

#[test]
fn test_help_lists_the_ansi_theme() {
    let output = command().arg("--help").output().unwrap();
    let help = String::from_utf8_lossy(&output.stdout);

    assert!(output.status.success());
    assert!(help.contains("ansi"), "{help}");
}
