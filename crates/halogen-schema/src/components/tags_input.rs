use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{FieldBase, is_false};
use crate::Color;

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
    /// Text shown before each tag in its chip, which the value doesn't hold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag_prefix: Option<String>,
    /// Text shown after each tag in its chip, which the value doesn't hold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag_suffix: Option<String>,
    /// The keys that add the tag typed so far, besides Enter.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub split_keys: Vec<SplitKey>,
    /// The color of the tags' chips. It defaults to the neutral one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    /// The fewest tags that may be added, when any is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_items: Option<u32>,
    /// The most tags that may be added. The renderer stops taking more once they are.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_items: Option<u32>,
    /// Whether the user may reorder the tags, by dragging their chips or with the keyboard.
    #[serde(default, skip_serializing_if = "is_false")]
    pub reorderable: bool,
    /// Whether each chip of a reorderable list also has buttons that move it back and forth.
    #[serde(default, skip_serializing_if = "is_false")]
    pub reorderable_with_buttons: bool,
}

builtin!(TagsInput);

/// A key that adds the tag typed so far, written as the `KeyboardEvent.key` it matches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub enum SplitKey {
    /// The Tab key, which adds the tag rather than moving on while the input holds text.
    #[serde(rename = "Tab")]
    Tab,
    /// The space bar, for tags of one word.
    #[serde(rename = " ")]
    Space,
    /// A comma.
    #[serde(rename = ",")]
    Comma,
    /// A semicolon.
    #[serde(rename = ";")]
    Semicolon,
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
        let keywords = round_trip(BuiltinComponent::TagsInput(TagsInput {
            field: field("keywords"),
            separator: Some(",".into()),
            suggestions: vec!["rust".into(), "laravel".into()],
            ..TagsInput::default()
        }));
        assert_eq!(keywords["component"], json!("TagsInput"));
        assert_eq!(keywords["separator"], json!(","));
        assert_eq!(keywords["suggestions"], json!(["rust", "laravel"]));

        let topics = round_trip(BuiltinComponent::TagsInput(TagsInput {
            field: field("topics"),
            ..TagsInput::default()
        }));
        for absent in [
            "separator",
            "suggestions",
            "tagPrefix",
            "tagSuffix",
            "splitKeys",
            "color",
            "minItems",
            "maxItems",
        ] {
            assert!(topics.get(absent).is_none(), "{absent}");
        }
    }

    #[test]
    fn round_trips_its_affixes_split_keys_and_counts() {
        let topics = round_trip(BuiltinComponent::TagsInput(TagsInput {
            field: field("topics"),
            tag_prefix: Some("#".into()),
            tag_suffix: Some("!".into()),
            split_keys: vec![SplitKey::Tab, SplitKey::Space, SplitKey::Comma, SplitKey::Semicolon],
            color: Some(Color::Info),
            min_items: Some(1),
            max_items: Some(5),
            ..TagsInput::default()
        }));
        assert_eq!(
            (&topics["tagPrefix"], &topics["tagSuffix"], &topics["color"]),
            (&json!("#"), &json!("!"), &json!("info"))
        );
        assert_eq!(topics["splitKeys"], json!(["Tab", " ", ",", ";"]));
        assert_eq!((&topics["minItems"], &topics["maxItems"]), (&json!(1), &json!(5)));
    }
}
