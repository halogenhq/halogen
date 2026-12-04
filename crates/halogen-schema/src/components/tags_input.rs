use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::FieldBase;

/// An input that collects tags, each typed and added on its own. The wire carries them as a list of
/// strings, which a text column stores joined by the `separator`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct TagsInput {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// The text that joins the tags in a text column. Typing or pasting it also adds the tags typed
    /// so far. A list column has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub separator: Option<String>,
    /// Tags that the input offers as the user types. The user may still add others.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub suggestions: Vec<String>,
}

builtin!(TagsInput);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::components::field::field;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let keywords = round_trip(BuiltinComponent::TagsInput(TagsInput {
            field: field("keywords"),
            separator: Some(",".into()),
            suggestions: vec!["rust".into(), "laravel".into()],
        }));
        assert_eq!(keywords["component"], json!("TagsInput"));
        assert_eq!(keywords["separator"], json!(","));
        assert_eq!(keywords["suggestions"], json!(["rust", "laravel"]));

        let topics = round_trip(BuiltinComponent::TagsInput(TagsInput {
            field: field("topics"),
            ..TagsInput::default()
        }));
        for absent in ["separator", "suggestions"] {
            assert!(topics.get(absent).is_none(), "{absent}");
        }
    }
}
