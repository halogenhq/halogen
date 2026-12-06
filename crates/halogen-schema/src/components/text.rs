use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{Breakpoints, ColumnSpan, Visibility};
use crate::Color;

/// A line of text among a form's components, which writes nothing.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS), ts(rename = "TextPrime"))]
#[serde(rename_all = "camelCase")]
pub struct Text {
    /// The words.
    pub content: String,
    /// The text's color. It defaults to the muted text's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    /// How many of its parent's grid columns the text spans. It defaults to all of them.
    #[serde(default, skip_serializing_if = "Breakpoints::is_empty")]
    pub column_span: Breakpoints<ColumnSpan>,
    /// The column of its parent's grid that the text starts at.
    #[serde(default, skip_serializing_if = "Breakpoints::is_empty")]
    pub column_start: Breakpoints<u8>,
    /// When the text is hidden.
    #[serde(flatten)]
    pub visibility: Visibility,
}

builtin!(Text);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let text = round_trip(BuiltinComponent::Text(Text {
            content: "Subscribers get it at 7 am.".into(),
            color: Some(Color::Gray),
            ..Text::default()
        }));
        assert_eq!(
            text,
            json!({ "component": "Text", "content": "Subscribers get it at 7 am.", "color": "gray" })
        );
    }
}
