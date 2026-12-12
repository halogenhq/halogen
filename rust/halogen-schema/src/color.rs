use serde::de::{self, Deserializer};
use serde::ser::Serializer;
use serde::{Deserialize, Serialize};

use crate::custom::{self, is_kebab_case};

/// A color from the panel's palette, as Filament names them, or one that the panel registers with
/// `Colors::register`, which [`Color::custom`] names. The renderer maps each one to a theme color
/// that works in light and dark mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
    /// A color that the panel registers under this kebab-case name, which the schema writes as
    /// `custom:<name>`. Build it with [`Color::custom`], which checks the name.
    Custom(&'static str),
}

impl Color {
    /// The color that the panel registers as `name` with `Colors::register("teal", "#0d9488")`,
    /// which goes wherever a built-in color goes, in a `const` too. The panel refuses to boot when a
    /// schema names a color that it doesn't register.
    ///
    /// # Panics
    ///
    /// When `name` isn't kebab-case, as `teal` and `brand-accent` are: lowercase letters and digits,
    /// in words joined by single hyphens. In a `const`, it fails to compile.
    #[track_caller]
    pub const fn custom(name: &'static str) -> Self {
        assert!(
            is_kebab_case(name),
            "a registered color's name is kebab-case, such as `teal` or `brand-accent`"
        );
        Self::Custom(name)
    }

    /// The name that the schema writes, such as `primary`, without a registered color's prefix.
    fn name(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Gray => "gray",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
            Self::Info => "info",
            Self::Custom(name) => name,
        }
    }
}

impl Serialize for Color {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Custom(name) => serializer.serialize_str(&format!("{}{name}", custom::PREFIX)),
            color => serializer.serialize_str(color.name()),
        }
    }
}

impl<'de> Deserialize<'de> for Color {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = String::deserialize(deserializer)?;
        let builtin = [
            Self::Primary,
            Self::Gray,
            Self::Success,
            Self::Warning,
            Self::Danger,
            Self::Info,
        ]
        .into_iter()
        .find(|color| color.name() == name);
        builtin
            .or_else(|| custom::read(&name).map(Self::Custom))
            .ok_or_else(|| de::Error::custom(format_args!("unknown color `{name}`")))
    }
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

    #[test]
    fn a_registered_color_serializes_under_its_prefix() {
        const TEAL: Color = Color::custom("teal");
        assert_eq!(round_trip(TEAL), json!("custom:teal"));
        assert_eq!(round_trip(Color::custom("brand-accent")), json!("custom:brand-accent"));
        for name in ["teal", "custom:", "custom:Teal", "custom:brand--accent", "custom:-teal"] {
            assert!(serde_json::from_value::<Color>(json!(name)).is_err(), "{name}");
        }
    }

    #[test]
    #[should_panic(expected = "a registered color's name is kebab-case")]
    fn a_registered_colors_name_is_kebab_case() {
        let _ = Color::custom("Brand accent");
    }
}
