use serde::{Deserialize, Serialize};

use super::{FieldBase, is_false};

/// A color input. The wire carries the color as CSS text in the picker's `format`: hex by default,
/// such as `#f59e0b`.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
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
