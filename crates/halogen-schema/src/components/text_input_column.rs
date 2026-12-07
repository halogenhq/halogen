use serde::{Deserialize, Serialize};
use serde_json::Number;

#[cfg(test)]
use ts_rs::TS;

use super::{ColumnBase, InputMode, TextInputType, is_false};
use crate::{Color, Icon};

/// A column whose cell is a single-line input that writes the record's column, through the
/// column-update endpoint, as the input is left or Enter is pressed. A number input's value is a
/// JSON number, or `null` for an empty input.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct TextInputColumn {
    /// The props every column has.
    #[serde(flatten)]
    pub column: ColumnBase,
    /// The input's `type`. It defaults to `text`.
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub input_type: Option<TextInputType>,
    /// The keyboard that the browser shows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_mode: Option<InputMode>,
    /// The interval a number input's arrows step by.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(type = "number"))]
    pub step: Option<Number>,
    /// Whether the column takes `null`, which the cell sends for an empty input.
    #[serde(default, skip_serializing_if = "is_false")]
    pub nullable: bool,
    /// The text shown while the input is empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    /// Text shown before the input, such as a currency's sign.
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
    /// The color of the prefix icon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefix_icon_color: Option<Color>,
    /// The color of the suffix icon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suffix_icon_color: Option<Color>,
    /// Whether the cell shows the new value only once the server saved it, rather than at once.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_optimistic: bool,
}

builtin_column!(TextInputColumn);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinColumn;
    use crate::components::column::column;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let price = round_trip(BuiltinColumn::TextInputColumn(TextInputColumn {
            column: column("price"),
            input_type: Some(TextInputType::Number),
            step: Some(Number::from(5)),
            prefix: Some("$".into()),
            ..TextInputColumn::default()
        }));
        assert_eq!(price["component"], json!("TextInputColumn"));
        assert_eq!(price["type"], json!("number"));
        assert_eq!(price["step"], json!(5));
        assert_eq!(price["prefix"], json!("$"));
    }
}
