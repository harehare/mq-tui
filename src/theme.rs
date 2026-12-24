//! Color palettes for the UI. `dark()` matches the original hardcoded colors;
//! `light()` swaps bright ANSI colors for darker ones that stay readable on
//! a white background.

use ratatui::style::{Color, Modifier, Style};

use crate::config::ThemeName;

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub accent: Color,
    pub muted: Color,
    pub selection_fg: Color,
    pub selection_bg: Color,
    pub header: Color,
    pub success: Color,
    pub keyword: Color,
    pub selector: Color,
    pub string_lit: Color,
    pub number_lit: Color,
    pub function: Color,
    pub pipe: Color,
    pub comment: Color,
    pub match_fg: Color,
    pub match_bg: Color,
    pub code_fg: Color,
    pub code_bg: Color,
    pub error: Color,
    pub error_bg: Color,
    no_color: bool,
}

impl Theme {
    pub fn from_name(name: ThemeName) -> Self {
        match name {
            ThemeName::Dark => Self::dark(),
            ThemeName::Light => Self::light(),
            ThemeName::Ansi => Self::ansi(),
        }
    }

    pub fn dark() -> Self {
        Self {
            accent: Color::Yellow,
            muted: Color::DarkGray,
            selection_fg: Color::White,
            selection_bg: Color::Rgb(60, 70, 90),
            header: Color::Cyan,
            success: Color::Green,
            keyword: Color::Magenta,
            selector: Color::Cyan,
            string_lit: Color::Green,
            number_lit: Color::LightMagenta,
            function: Color::LightBlue,
            pipe: Color::Yellow,
            comment: Color::DarkGray,
            match_fg: Color::Black,
            match_bg: Color::Yellow,
            code_fg: Color::White,
            code_bg: Color::Rgb(40, 40, 40),
            error: Color::Red,
            error_bg: Color::Red,
            no_color: false,
        }
    }

    pub fn light() -> Self {
        Self {
            accent: Color::Rgb(150, 100, 0),
            muted: Color::DarkGray,
            selection_fg: Color::White,
            selection_bg: Color::Rgb(0, 90, 200),
            header: Color::Blue,
            success: Color::Rgb(0, 120, 0),
            keyword: Color::Rgb(150, 0, 130),
            selector: Color::Blue,
            string_lit: Color::Rgb(0, 120, 0),
            number_lit: Color::Rgb(130, 0, 150),
            function: Color::Rgb(0, 80, 200),
            pipe: Color::Rgb(150, 100, 0),
            comment: Color::DarkGray,
            match_fg: Color::Black,
            match_bg: Color::Rgb(255, 210, 0),
            code_fg: Color::Black,
            code_bg: Color::Rgb(225, 225, 225),
            error: Color::Rgb(180, 0, 0),
            error_bg: Color::Rgb(180, 0, 0),
            no_color: false,
        }
    }

    pub fn ansi() -> Self {
        Self {
            accent: Color::Yellow,
            muted: Color::DarkGray,
            selection_fg: Color::Black,
            selection_bg: Color::Cyan,
            header: Color::LightBlue,
            success: Color::Green,
            keyword: Color::Magenta,
            selector: Color::Cyan,
            string_lit: Color::Green,
            number_lit: Color::LightMagenta,
            function: Color::LightBlue,
            pipe: Color::Yellow,
            comment: Color::DarkGray,
            match_fg: Color::Black,
            match_bg: Color::Yellow,
            code_fg: Color::White,
            code_bg: Color::Black,
            error: Color::Red,
            error_bg: Color::Red,
            no_color: false,
        }
    }

    pub fn no_color() -> Self {
        Self {
            accent: Color::Reset,
            muted: Color::Reset,
            selection_fg: Color::Reset,
            selection_bg: Color::Reset,
            header: Color::Reset,
            success: Color::Reset,
            keyword: Color::Reset,
            selector: Color::Reset,
            string_lit: Color::Reset,
            number_lit: Color::Reset,
            function: Color::Reset,
            pipe: Color::Reset,
            comment: Color::Reset,
            match_fg: Color::Reset,
            match_bg: Color::Reset,
            code_fg: Color::Reset,
            code_bg: Color::Reset,
            error: Color::Reset,
            error_bg: Color::Reset,
            no_color: true,
        }
    }

    pub fn selection_style(&self, background: Color) -> Style {
        let style = Style::default().fg(self.selection_fg).bg(background);
        if self.no_color {
            style.add_modifier(Modifier::REVERSED | Modifier::BOLD)
        } else {
            style
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_name_selects_correct_palette() {
        let dark = Theme::from_name(ThemeName::Dark);
        let light = Theme::from_name(ThemeName::Light);
        assert_eq!(dark.accent, Color::Yellow);
        assert_ne!(dark.accent, light.accent);
    }

    #[test]
    fn test_ansi_palette_uses_terminal_colors_only() {
        let theme = Theme::from_name(ThemeName::Ansi);
        let colors = [
            theme.accent,
            theme.muted,
            theme.selection_fg,
            theme.selection_bg,
            theme.header,
            theme.success,
            theme.keyword,
            theme.selector,
            theme.string_lit,
            theme.number_lit,
            theme.function,
            theme.pipe,
            theme.comment,
            theme.match_fg,
            theme.match_bg,
            theme.code_fg,
            theme.code_bg,
            theme.error,
            theme.error_bg,
        ];
        assert!(colors.iter().all(|color| matches!(
            color,
            Color::Black
                | Color::DarkGray
                | Color::Gray
                | Color::White
                | Color::Red
                | Color::LightRed
                | Color::Green
                | Color::LightGreen
                | Color::Yellow
                | Color::LightYellow
                | Color::Blue
                | Color::LightBlue
                | Color::Magenta
                | Color::LightMagenta
                | Color::Cyan
                | Color::LightCyan
        )));
    }

    #[test]
    fn test_no_color_palette_resets_every_color() {
        let theme = Theme::no_color();
        let colors = [
            theme.accent,
            theme.muted,
            theme.selection_fg,
            theme.selection_bg,
            theme.header,
            theme.success,
            theme.keyword,
            theme.selector,
            theme.string_lit,
            theme.number_lit,
            theme.function,
            theme.pipe,
            theme.comment,
            theme.match_fg,
            theme.match_bg,
            theme.code_fg,
            theme.code_bg,
            theme.error,
            theme.error_bg,
        ];
        assert!(colors.iter().all(|color| *color == Color::Reset));
    }

    #[test]
    fn test_no_color_selection_uses_modifiers_instead_of_colors() {
        let style = Theme::no_color().selection_style(Color::Reset);
        assert!(style.add_modifier.contains(Modifier::REVERSED));
        assert!(style.add_modifier.contains(Modifier::BOLD));
    }
}
