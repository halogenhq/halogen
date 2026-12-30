use serde::{Deserialize, Serialize};

use super::{FieldBase, is_false};

/// A slider over a number, or with `range`, over a pair of numbers from a low end to a high end,
/// whose thumbs move from `minValue` to `maxValue` by `step`. The wire carries the number, or the pair
/// as a JSON array.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Slider {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// The lowest value.
    pub min_value: f64,
    /// The highest value.
    pub max_value: f64,
    /// The amount each move adds or takes away: the value is `minValue` plus a multiple of it.
    pub step: Option<f64>,
    /// Whether the value is a pair, a low end and a high end, each with a thumb of its own.
    #[serde(default, skip_serializing_if = "is_false")]
    pub range: bool,
    /// Whether the column takes `null`, which a slider never sends, so that an empty value shows the
    /// thumbs at the lowest value.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
}

builtin!(Slider);
