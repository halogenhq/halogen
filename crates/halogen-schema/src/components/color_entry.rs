use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{EntryBase, is_false};

/// An entry that shows its value, a CSS color such as `#2563eb`, as a swatch named by the color, as a
/// [`ColorColumn`](super::ColorColumn) does. A list shows a swatch per color.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::components::entry;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let color = round_trip(BuiltinComponent::ColorEntry(ColorEntry {
            entry: entry("color"),
            copyable: true,
            ..ColorEntry::default()
        }));
        assert_eq!(
            (&color["component"], &color["copyable"]),
            (&json!("ColorEntry"), &json!(true))
        );
        assert!(color.get("wrap").is_none());
    }
}
