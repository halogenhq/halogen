use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{FieldBase, is_false};

/// A color input. The wire carries the color as CSS text in the picker's `format`: hex by default,
/// such as `#f59e0b`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ColorPicker {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// Whether the column takes `null`, which an empty input then sends, and which a button clears
    /// the color to.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
    /// How the color is written. It defaults to hex.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<ColorFormat>,
    /// Whether the color may be transparent, which a slider then sets.
    #[serde(default, skip_serializing_if = "is_false")]
    pub alpha: bool,
    /// Colors that the picker offers to choose at once, as CSS colors.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub swatches: Vec<String>,
}

builtin!(ColorPicker);

/// How a color picker writes its color: as CSS text in one of these notations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "lowercase")]
pub enum ColorFormat {
    /// `#f59e0b`, or with transparency, `#f59e0b80`.
    Hex,
    /// `rgb(245 158 11)`, or with transparency, `rgb(245 158 11 / 0.5)`.
    Rgb,
    /// `hsl(37.69 92.13% 50.2%)`.
    Hsl,
    /// `oklch(0.7686 0.1647 70.08)`.
    Oklch,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::components::field::field;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let color = round_trip(BuiltinComponent::ColorPicker(ColorPicker {
            field: field("color"),
            nullable: true,
            ..ColorPicker::default()
        }));
        assert_eq!(color["component"], json!("ColorPicker"));
        assert_eq!(color["nullable"], json!(true));
        for absent in ["format", "alpha", "swatches"] {
            assert!(color.get(absent).is_none(), "{absent}");
        }

        let accent = round_trip(BuiltinComponent::ColorPicker(ColorPicker {
            field: field("accent"),
            format: Some(ColorFormat::Oklch),
            alpha: true,
            swatches: vec!["#ef4444".into()],
            ..ColorPicker::default()
        }));
        assert_eq!(
            (&accent["format"], &accent["alpha"], &accent["swatches"]),
            (&json!("oklch"), &json!(true), &json!(["#ef4444"]))
        );
    }
}
