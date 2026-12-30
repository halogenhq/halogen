use serde::{Deserialize, Serialize};

use super::{EntryBase, is_false};

/// An entry that shows its value, a CSS color such as `#2563eb`, as a swatch named by the color, as a
/// [`ColorColumn`](super::ColorColumn) does. A list shows a swatch per color.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ColorEntry {
    /// The props every entry has.
    #[serde(flatten)]
    pub entry: EntryBase,
    /// Whether a button copies the color to the clipboard.
    #[serde(default, skip_serializing_if = "is_false")]
    pub copyable: bool,
    /// Whether the swatches of a list wrap onto more lines, rather than staying on one.
    #[serde(default, skip_serializing_if = "is_false")]
    pub wrap: bool,
}

builtin!(ColorEntry);
