use serde::{Deserialize, Serialize};
use serde_json::Number;

#[cfg(test)]
use ts_rs::TS;

use super::{FieldBase, is_false};

/// A number input. The wire carries the value as a JSON number, or `null` for an empty input.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct NumberInput {
    #[serde(flatten)]
    pub field: FieldBase,
    /// Whether the column takes `null`, which the renderer sends for an empty input.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
    /// Whether the value must be a whole number. The input then steps by 1 unless `step` says otherwise.
    #[serde(default, skip_serializing_if = "is_false")]
    pub integer: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(type = "number"))]
    pub min: Option<Number>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(type = "number"))]
    pub max: Option<Number>,
    /// The interval the input's arrows step by. Without it, a decimal input takes any value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(type = "number"))]
    pub step: Option<Number>,
}

builtin!(NumberInput);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::components::field::field;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let rating = round_trip(BuiltinComponent::NumberInput(NumberInput {
            field: field("rating"),
            nullable: true,
            min: Some(0.into()),
            max: Number::from_f64(5.5),
            step: Number::from_f64(0.5),
            ..NumberInput::default()
        }));
        assert_eq!(
            rating,
            json!({
                "component": "NumberInput",
                "name": "rating",
                "label": "Label",
                "required": false,
                "nullable": true,
                "min": 0,
                "max": 5.5,
                "step": 0.5,
            })
        );
        let views = round_trip(BuiltinComponent::NumberInput(NumberInput {
            field: field("views"),
            integer: true,
            ..NumberInput::default()
        }));
        assert_eq!(views["integer"], json!(true));
        assert!(views.get("nullable").is_none() && views.get("step").is_none());
    }
}
