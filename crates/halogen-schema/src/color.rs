use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

/// A color from the panel's palette, as Filament names them. The renderer maps each one to a theme
/// color that works in light and dark mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "lowercase")]
pub enum Color {
    /// The panel's brand color.
    Primary,
    /// A neutral gray.
    Gray,
    /// Green, for what went well.
    Success,
    /// Amber, for what needs care.
    Warning,
    /// Red, for what failed or destroys.
    Danger,
    /// Blue, for what informs.
    Info,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::tests::round_trip;

    #[test]
    fn colors_are_lowercase() {
        assert_eq!(round_trip(Color::Primary), json!("primary"));
        assert_eq!(round_trip(Color::Danger), json!("danger"));
    }
}
