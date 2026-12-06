use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{FieldBase, is_false};

/// A slider over a number, or with `range`, over a pair of numbers from a low end to a high end,
/// whose thumbs move from `minValue` to `maxValue` by `step`. The wire carries the number, or the pair
/// as a JSON array.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::components::field::field;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let volume = round_trip(BuiltinComponent::Slider(Slider {
            field: field("volume"),
            min_value: 0.0,
            max_value: 100.0,
            ..Slider::default()
        }));
        assert_eq!(volume["component"], json!("Slider"));
        assert_eq!((&volume["minValue"], &volume["maxValue"]), (&json!(0.0), &json!(100.0)));
        for absent in ["step", "range", "nullable"] {
            assert!(volume.get(absent).is_none(), "{absent}");
        }
        let prices = round_trip(BuiltinComponent::Slider(Slider {
            field: field("prices"),
            min_value: 10.0,
            max_value: 500.0,
            step: Some(10.0),
            range: true,
            nullable: true,
        }));
        assert_eq!(prices["step"], json!(10.0));
        assert_eq!((&prices["range"], &prices["nullable"]), (&json!(true), &json!(true)));
    }
}
