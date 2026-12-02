/// A color from the panel's palette, as Filament names them. The renderer maps each one to a theme
/// color that works in light and dark mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    Primary,
    Gray,
    Success,
    Warning,
    Danger,
    Info,
}

impl Color {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Gray => "gray",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
            Self::Info => "info",
        }
    }
}
