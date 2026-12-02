use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{FieldBase, is_false};

/// A single-line text input.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct TextInput {
    #[serde(flatten)]
    pub field: FieldBase,
    /// The input's `type`. It defaults to `text`.
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub input_type: Option<TextInputType>,
    /// Whether the column takes `null`, which the renderer sends for an empty input.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_length: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_length: Option<usize>,
    /// A regex that the whole value must match, as the input's `pattern` checks it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
    /// The keyboard that the browser shows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_mode: Option<InputMode>,
    /// Text shown before the input, such as a URL's start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    /// Text shown after the input, such as a unit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suffix: Option<String>,
}

builtin!(TextInput);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "lowercase")]
pub enum TextInputType {
    Email,
    Password,
}

/// A text input's `inputMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "lowercase")]
pub enum InputMode {
    Decimal,
    Numeric,
    Tel,
    Url,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::components::field::field;
    use crate::tests::round_trip;
    use crate::{BuiltinComponent, ColumnSpan, Component, Operation};

    #[test]
    fn round_trips_and_converts_into_an_open_component() {
        let password = BuiltinComponent::TextInput(TextInput {
            field: FieldBase {
                required: true,
                hidden_on: vec![Operation::Edit],
                column_span: Some(ColumnSpan::Full),
                ..field("password")
            },
            input_type: Some(TextInputType::Password),
            max_length: Some(72),
            ..TextInput::default()
        });
        let expected = json!({
            "component": "TextInput",
            "name": "password",
            "label": "Label",
            "required": true,
            "hiddenOn": ["edit"],
            "columnSpan": "full",
            "type": "password",
            "maxLength": 72,
        });
        assert_eq!(round_trip(password.clone()), expected);
        assert_eq!(serde_json::to_value(Component::from(password)).unwrap(), expected);
        let price = round_trip(BuiltinComponent::TextInput(TextInput {
            field: field("price"),
            prefix: Some("$".into()),
            suffix: Some("USD".into()),
            ..TextInput::default()
        }));
        assert_eq!((&price["prefix"], &price["suffix"]), (&json!("$"), &json!("USD")));
    }
}
