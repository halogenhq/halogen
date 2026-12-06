use serde::{Deserialize, Serialize};
use serde_json::Number;

#[cfg(test)]
use ts_rs::TS;

use super::{FieldBase, is_false};
use crate::Icon;

/// A single-line input of text or a number. A number input's value is a JSON number, or `null` for
/// an empty input.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct TextInput {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// The input's `type`. It defaults to `text`.
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub input_type: Option<TextInputType>,
    /// Whether a button shows and hides a password as typed.
    #[serde(default, skip_serializing_if = "is_false")]
    pub revealable: bool,
    /// What the browser may fill the input with, an `autocomplete` token such as `username` or
    /// `current-password`. A password defaults to `new-password`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub autocomplete: Option<String>,
    /// Whether the column takes `null`, which the renderer sends for an empty input.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
    /// The most characters the value may have.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_length: Option<usize>,
    /// The fewest characters the value may have.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_length: Option<usize>,
    /// A regex that the whole value must match, as the input's `pattern` checks it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
    /// The keyboard that the browser shows. A number input whose mode is `numeric` steps by 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_mode: Option<InputMode>,
    /// The smallest number a number input takes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(type = "number"))]
    pub min_value: Option<Number>,
    /// The largest number a number input takes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(type = "number"))]
    pub max_value: Option<Number>,
    /// The interval a number input's arrows step by. Without it, an integer steps by 1 and a decimal
    /// takes any value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(type = "number"))]
    pub step: Option<Number>,
    /// Text shown before the input, such as a URL's start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    /// Text shown after the input, such as a unit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suffix: Option<String>,
    /// An icon shown before the input, after the prefix.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefix_icon: Option<Icon>,
    /// An icon shown after the input, before the suffix.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suffix_icon: Option<Icon>,
}

builtin!(TextInput);

/// A text input's `type`, when it isn't `text`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "lowercase")]
pub enum TextInputType {
    /// An email address, which the browser checks and offers a keyboard for.
    Email,
    /// A number, which the form submits as a JSON number.
    Number,
    /// A password, whose characters the input hides.
    Password,
}

/// A text input's `inputMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "lowercase")]
pub enum InputMode {
    /// Digits and a decimal separator.
    Decimal,
    /// Digits only.
    Numeric,
    /// A telephone keypad.
    Tel,
    /// A keyboard for URLs.
    Url,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::components::field::field;
    use crate::tests::round_trip;
    use crate::{Breakpoints, BuiltinComponent, ColumnSpan, Component, Operation};

    #[test]
    fn round_trips_and_converts_into_an_open_component() {
        let password = BuiltinComponent::TextInput(TextInput {
            field: FieldBase {
                required: true,
                hidden_on: vec![Operation::Edit],
                column_span: Breakpoints::all(ColumnSpan::Full),
                ..field("password")
            },
            input_type: Some(TextInputType::Password),
            revealable: true,
            max_length: Some(72),
            ..TextInput::default()
        });
        let expected = json!({
            "component": "TextInput",
            "name": "password",
            "label": "Label",
            "required": true,
            "hiddenOn": ["edit"],
            "columnSpan": { "default": "full" },
            "type": "password",
            "revealable": true,
            "maxLength": 72,
        });
        assert_eq!(round_trip(password.clone()), expected);
        assert_eq!(serde_json::to_value(Component::from(password)).unwrap(), expected);
        let price = round_trip(BuiltinComponent::TextInput(TextInput {
            field: field("price"),
            prefix: Some("$".into()),
            suffix: Some("USD".into()),
            prefix_icon: Some(Icon::Banknote),
            ..TextInput::default()
        }));
        assert_eq!((&price["prefix"], &price["suffix"]), (&json!("$"), &json!("USD")));
        assert_eq!(price["prefixIcon"], json!("banknote"));
    }

    #[test]
    fn a_number_input_carries_its_bounds_as_numbers() {
        let rating = round_trip(BuiltinComponent::TextInput(TextInput {
            field: field("rating"),
            input_type: Some(TextInputType::Number),
            nullable: true,
            input_mode: Some(InputMode::Decimal),
            min_value: Some(0.into()),
            max_value: Number::from_f64(5.5),
            step: Number::from_f64(0.5),
            ..TextInput::default()
        }));
        assert_eq!(
            rating,
            json!({
                "component": "TextInput",
                "name": "rating",
                "label": "Label",
                "required": false,
                "type": "number",
                "nullable": true,
                "inputMode": "decimal",
                "minValue": 0,
                "maxValue": 5.5,
                "step": 0.5,
            })
        );
    }
}
