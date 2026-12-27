use clap::Parser;
use miette::{IntoDiagnostic, WrapErr, miette};
use mq_tui::{App, ThemeName};
use std::fs;
use std::io::{self, IsTerminal, Read};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "mq-tui")]
#[command(author = env!("CARGO_PKG_AUTHORS"))]
#[command(version = env!("CARGO_PKG_VERSION"))]
#[command(about = "TUI for mq, a jq-like Markdown processing tool", long_about = None)]
#[command(after_help = "Examples:\n\n
    Open a Markdown file:\n
    $ mq-tui README.md\n\n
    Open multiple Markdown files as tabs:\n
    $ mq-tui README.md CHANGELOG.md\n\n
    Watch a file and reload automatically when it changes:\n
    $ mq-tui --watch README.md\n\n
    Read from stdin:\n
    $ cat README.md | mq-tui\n\n
    Use with mq CLI:\n
    $ mq tui file.md")]
struct Cli {
    /// Paths to the Markdown files to open (each opens as a tab)
    #[arg(value_name = "FILE")]
    file_paths: Vec<PathBuf>,

    /// Watch opened files and reload automatically when they change on disk
    #[arg(short, long)]
    watch: bool,

    /// Color theme (overrides config.toml for this run)
    #[arg(long, value_name = "THEME")]
    theme: Option<ThemeName>,

    /// Hide the persistent key-hint bar (overrides config.toml for this run)
    #[arg(long)]
    no_hints: bool,
}

fn apply_theme_override(app: &mut App, theme: Option<ThemeName>, no_color: bool) {
    if let Some(theme) = theme {
        app.set_theme_name(theme);
    } else if no_color {
        app.set_no_color(true);
    }
}

/// Rejects invalid UTF-8 instead of lossy decoding, so content is never silently altered.
fn decode_utf8(bytes: Vec<u8>, source: &str) -> miette::Result<String> {
    String::from_utf8(bytes).map_err(|err| {
        miette!(
            help = "Convert the input to UTF-8 (e.g. with `iconv`) and try again.",
            "{source} is not valid UTF-8 (invalid byte at offset {})",
            err.utf8_error().valid_up_to()
        )
    })
}

fn main() -> miette::Result<()> {
    let cli = Cli::parse();

    let mut app = if !cli.file_paths.is_empty() {
        let mut files = Vec::with_capacity(cli.file_paths.len());
        for file_path in &cli.file_paths {
            let source = format!("'{}'", file_path.display());
            let bytes = fs::read(file_path)
                .into_diagnostic()
                .wrap_err_with(|| format!("Could not read {source}"))?;
            let content = decode_utf8(bytes, &source)?;
            let filename = file_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("file.md")
                .to_string();
            files.push((content, filename, file_path.clone()));
        }
        App::with_files_with_paths(files)
    } else if !io::stdin().is_terminal() {
        if cli.watch {
            return Err(miette!("--watch cannot be used when reading from stdin"));
        }
        let mut bytes = Vec::new();
        io::stdin()
            .read_to_end(&mut bytes)
            .into_diagnostic()
            .wrap_err("Could not read stdin")?;
        let content = decode_utf8(bytes, "stdin")?;
        App::with_file(content, "stdin".to_string())
    } else {
        return Err(miette!(
            "No file path provided.\nUsage: mq-tui <FILE>...\nFor more information, try '--help'"
        ));
    };

    if cli.watch {
        app.set_watch(true);
    }
    apply_theme_override(&mut app, cli.theme, std::env::var_os("NO_COLOR").is_some());
    if cli.no_hints {
        app.set_show_hint_bar(false);
    }

    app.run()?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;
    use ratatui::style::Color;

    #[test]
    fn test_help_uses_the_binary_name_and_mq_subcommand() {
        let help = Cli::command().render_long_help().to_string();

        assert!(help.contains("Usage: mq-tui "), "{help}");
        assert!(help.contains("$ mq-tui README.md"), "{help}");
        assert!(help.contains("$ cat README.md | mq-tui"), "{help}");
        assert!(help.contains("$ mq tui file.md"), "{help}");
        assert!(!help.contains("mq_tui"), "{help}");
    }

    #[test]
    fn test_ansi_is_a_cli_theme() {
        let cli = Cli::try_parse_from(["mq-tui", "--theme", "ansi"]).unwrap();
        assert_eq!(cli.theme, Some(ThemeName::Ansi));
    }

    #[test]
    fn test_no_color_applies_without_an_explicit_theme() {
        let mut app = App::new("# Test".to_string());
        apply_theme_override(&mut app, None, true);
        assert_eq!(app.theme().accent, Color::Reset);
    }

    #[test]
    fn test_explicit_theme_overrides_no_color() {
        let mut app = App::new("# Test".to_string());
        apply_theme_override(&mut app, Some(ThemeName::Ansi), true);
        assert_eq!(app.theme().accent, Color::Yellow);
    }
}
