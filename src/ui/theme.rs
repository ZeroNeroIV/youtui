use ratatui::style::Color;

#[derive(Debug, Clone)]
pub struct Theme {
    pub name: String,
    pub foreground: Color,
    pub background: Color,
    pub accent: Color,
    pub secondary: Color,
    pub selection_fg: Color,
    pub selection_bg: Color,
}

impl Theme {
    pub fn default_theme() -> Self {
        Self::dark()
    }

    pub fn dark() -> Self {
        Self {
            name: "dark".to_string(),
            foreground: Color::White,
            background: Color::Black,
            accent: Color::Cyan,
            secondary: Color::Gray,
            selection_fg: Color::Black,
            selection_bg: Color::Cyan,
        }
    }

    pub fn light() -> Self {
        Self {
            name: "light".to_string(),
            foreground: Color::Black,
            background: Color::White,
            accent: Color::Blue,
            secondary: Color::DarkGray,
            selection_fg: Color::White,
            selection_bg: Color::Blue,
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "dark" => Some(Self::dark()),
            "light" => Some(Self::light()),
            _ => None,
        }
    }
}
