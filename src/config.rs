//! User-editable app settings (theme, hint bar visibility, ...), read from
//! the user's config directory next to the favorite queries file. The app
//! only reads this file; CLI flags override it for a single run.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Default,
    serde::Serialize,
    serde::Deserialize,
    clap::ValueEnum,
)]
#[serde(rename_all = "lowercase")]
#[value(rename_all = "lowercase")]
pub enum ThemeName {
    #[default]
    Dark,
    Light,
    Ansi,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Config {
    /// Whether to show the persistent, mode-specific key-hint bar above the status line.
    pub show_hint_bar: bool,
    /// Color theme applied to the UI.
    pub theme: ThemeName,
    /// Enlarge H1/H2 in the preview on terminals supporting kitty's text sizing protocol.
    pub scale_headings: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            show_hint_bar: true,
            theme: ThemeName::default(),
            scale_headings: true,
        }
    }
}

/// `<config dir>/mq-tui/config.toml`, honoring `XDG_CONFIG_HOME`/`APPDATA`.
fn config_path() -> Option<PathBuf> {
    let dir = if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        PathBuf::from(xdg)
    } else if cfg!(windows) {
        PathBuf::from(std::env::var("APPDATA").ok()?)
    } else {
        PathBuf::from(std::env::var("HOME").ok()?).join(".config")
    };
    Some(dir.join("mq-tui").join("config.toml"))
}

/// Load settings from disk, or defaults if the file is missing.
pub fn load() -> Result<Config, String> {
    config_path().map_or_else(|| Ok(Config::default()), |path| read_toml(&path))
}

/// Read a TOML file, or the default if it does not exist. The error is a
/// single line that names the file, so it fits in the status line.
pub(crate) fn read_toml<T: serde::de::DeserializeOwned + Default>(
    path: &Path,
) -> Result<T, String> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let content = match std::fs::read_to_string(path) {
        Ok(content) => content,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(T::default()),
        Err(err) => return Err(format!("{name}: {err}")),
    };
    toml::from_str(&content).map_err(|err| {
        let full = err.to_string();
        let position = full.lines().next().unwrap_or_default();
        format!("{name}: {position}: {}", err.message().replace('\n', ", "))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert!(config.show_hint_bar);
        assert_eq!(config.theme, ThemeName::Dark);
    }

    #[test]
    fn test_roundtrip_serialization() {
        let config = Config {
            show_hint_bar: false,
            theme: ThemeName::Light,
            scale_headings: false,
        };
        let content = toml::to_string_pretty(&config).unwrap();
        let parsed: Config = toml::from_str(&content).unwrap();
        assert!(!parsed.show_hint_bar);
        assert!(!parsed.scale_headings);
        assert_eq!(parsed.theme, ThemeName::Light);
    }

    #[test]
    fn test_load_missing_file_returns_default() {
        let path = std::env::temp_dir().join("mq-tui-test-config-does-not-exist.toml");
        let config: Config = read_toml(&path).unwrap();
        assert!(config.show_hint_bar);
    }

    #[test]
    fn test_load_from_partial_toml_fills_defaults() {
        let path = std::env::temp_dir().join(format!(
            "mq-tui-test-config-{}-{:?}.toml",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::write(&path, "theme = \"light\"\n").unwrap();
        let config: Config = read_toml(&path).unwrap();
        std::fs::remove_file(&path).ok();

        assert!(config.show_hint_bar);
        assert_eq!(config.theme, ThemeName::Light);
    }

    #[test]
    fn test_invalid_toml_is_reported_on_one_line() {
        let path = std::env::temp_dir().join(format!(
            "mq-tui-test-invalid-{}-{:?}.toml",
            std::process::id(),
            std::thread::current().id()
        ));
        for (content, position, reason) in [
            ("theme = \"drak\"\n", "line 1, column 9", "`drak`"),
            ("show_hint_bar = false\ntheme = \n", "line 2", "string"),
        ] {
            std::fs::write(&path, content).unwrap();
            let error = read_toml::<Config>(&path).unwrap_err();
            std::fs::remove_file(&path).ok();

            assert!(error.starts_with("mq-tui-test-invalid-"), "{error}");
            assert!(error.contains(position), "{error}");
            assert!(error.contains(reason), "{error}");
            assert_eq!(error.lines().count(), 1, "{error}");
        }
    }

    #[test]
    fn test_ansi_theme_can_be_selected_in_config() {
        let config: Config = toml::from_str("theme = \"ansi\"\n").unwrap();
        assert_eq!(config.theme, ThemeName::Ansi);
    }
}
