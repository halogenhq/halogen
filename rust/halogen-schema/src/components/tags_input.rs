use serde::{Deserialize, Serialize};

use super::{FieldBase, is_false};
use crate::Color;

/// An input that collects tags, each typed and added on its own. The wire carries them as a list of
/// strings, which a text column stores joined by the `separator`.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TagsInput {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// The text that joins the tags in a text column. Typing or pasting it also adds the tags typed
    /// so far. A list column has none.
    pub separator: Option<String>,
    /// Tags that the input offers as the user types. The user may add others too, unless
    /// [`without_new_tags`](Self::without_new_tags).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub suggestions: Vec<String>,
    /// Whether the server finds more tags to suggest as the user types, from the field-options
    /// endpoint's `?search=`. An option's value is the tag.
    #[serde(default, skip_serializing_if = "is_false")]
    pub search_results: bool,
    /// How long, in milliseconds, the user's typing pauses before a search goes to the server.
    pub search_debounce: Option<u32>,
    /// Whether the user adds only the tags that the input suggests. Those that the record holds stay.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_new_tags: bool,
    /// The text shown when no suggested tag matches, in place of the catalog's, while the input takes
    /// no new tags.
    pub empty_message: Option<String>,
    /// Text shown before each tag in its chip, which the value doesn't hold.
    pub tag_prefix: Option<String>,
    /// Text shown after each tag in its chip, which the value doesn't hold.
    pub tag_suffix: Option<String>,
    /// The keys that add the tag typed so far, besides Enter.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub split_keys: Vec<SplitKey>,
    /// The color of the tags' chips. It defaults to the neutral one.
    pub color: Option<Color>,
    /// The fewest tags to add. An empty list falls short of it too.
    pub min_items: Option<u32>,
    /// The most tags that may be added. The renderer stops taking more once they are.
    pub max_items: Option<u32>,
    /// Whether the user may reorder the tags, by dragging their chips or with the keyboard.
    #[serde(default, skip_serializing_if = "is_false")]
    pub reorderable: bool,
    /// Whether the handle alone moves a chip, without the buttons that move it back and forth.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_reordering_buttons: bool,
}

builtin!(TagsInput);

/// A key that adds the tag typed so far, written as the `KeyboardEvent.key` it matches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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
