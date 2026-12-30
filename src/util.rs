use crossterm::{
    cursor::Show,
    event::{DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use miette::IntoDiagnostic;
use ratatui::prelude::*;
use std::{
    io, panic,
    sync::atomic::{AtomicBool, Ordering},
};

/// Whether the terminal likely supports kitty's text sizing protocol (OSC 66).
/// Env-based; multiplexers are excluded since they swallow the sequence.
pub fn supports_text_sizing() -> bool {
    let in_multiplexer = std::env::var_os("TMUX").is_some() || std::env::var_os("STY").is_some();
    !in_multiplexer
        && (std::env::var_os("KITTY_WINDOW_ID").is_some()
            || std::env::var("TERM").is_ok_and(|t| t == "xterm-kitty"))
}

static TERMINAL_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Restores the terminal when dropped, so early returns do not leave it in raw mode.
pub struct TerminalGuard;

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        restore_terminal();
    }
}

pub fn setup_terminal() -> miette::Result<(Terminal<CrosstermBackend<io::Stdout>>, TerminalGuard)> {
    enable_raw_mode().into_diagnostic()?;
    TERMINAL_ACTIVE.store(true, Ordering::SeqCst);
    let guard = TerminalGuard;
    // Release builds abort on panic, so the guard alone is not enough.
    let previous_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        restore_terminal();
        previous_hook(info);
    }));

    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture).into_diagnostic()?;
    // Unsupported on the legacy Windows console, where pastes stay plain key events.
    let _ = execute!(stdout, EnableBracketedPaste);

    let backend = CrosstermBackend::new(stdout);
    let terminal = Terminal::new(backend).into_diagnostic()?;

    Ok((terminal, guard))
}

/// Only the first call after setup acts: leaving the alternate screen twice
/// would move the cursor back over the panic message.
fn restore_terminal() {
    if TERMINAL_ACTIVE.swap(false, Ordering::SeqCst) {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), DisableBracketedPaste);
        let _ = execute!(
            io::stdout(),
            LeaveAlternateScreen,
            DisableMouseCapture,
            Show
        );
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use std::process::{Command, Stdio};

    const LEAVE_ALTERNATE_SCREEN: &str = "\x1b[?1049l";

    /// Runs an ignored test of this binary in a pseudo terminal and returns its output.
    fn run_in_pty(test: &str) -> String {
        let exe = std::env::current_exe().unwrap();
        let command = format!(
            "'{}' --exact util::tests::{test} --ignored --nocapture; stty -a",
            exe.display()
        );
        let output = Command::new("script")
            .args(["-qec", &command, "/dev/null"])
            .env("SHELL", "/bin/sh")
            .stdin(Stdio::null())
            .output()
            .expect("script (util-linux) is needed for this test");
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    fn assert_restored_before(output: &str, message: &str) {
        let (before, after) = output.split_once(message).expect(output);
        assert_eq!(
            before.matches(LEAVE_ALTERNATE_SCREEN).count(),
            1,
            "{output:?}"
        );
        assert!(before.contains("\x1b[?1000l"), "{output:?}");
        assert!(before.contains("\x1b[?2004l"), "{output:?}");
        assert!(before.contains("\x1b[?25h"), "{output:?}");
        assert!(!after.contains(LEAVE_ALTERNATE_SCREEN), "{output:?}");
        assert!(
            after.split_whitespace().any(|word| word == "icanon"),
            "{output:?}"
        );
    }

    #[test]
    #[ignore = "helper for test_terminal_is_restored_after_an_error"]
    fn child_error() {
        fn run() -> miette::Result<()> {
            let _terminal = setup_terminal()?;
            Err(miette::miette!("early exit"))
        }
        println!("{}", run().unwrap_err());
    }

    #[test]
    #[ignore = "helper for test_terminal_is_restored_before_the_panic_message"]
    fn child_panic() {
        let _terminal = setup_terminal().unwrap();
        panic!("boom");
    }

    #[test]
    fn test_terminal_is_restored_after_an_error() {
        assert_restored_before(&run_in_pty("child_error"), "early exit");
    }

    #[test]
    fn test_terminal_is_restored_before_the_panic_message() {
        assert_restored_before(&run_in_pty("child_panic"), "boom");
    }
}
