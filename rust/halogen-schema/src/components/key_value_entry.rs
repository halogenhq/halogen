use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::EntryBase;

/// An entry that shows a JSON object of text as a table, one row per key.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct KeyValueEntry {
    /// The props every entry has.
    #[serde(flatten)]
    pub entry: EntryBase,
    /// The heading of the keys' column. The renderer's default is the catalog's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_label: Option<String>,
    /// The heading of the values' column. The renderer's default is the catalog's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value_label: Option<String>,
}

builtin!(KeyValueEntry);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::components::entry;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let details = round_trip(BuiltinComponent::KeyValueEntry(KeyValueEntry {
            entry: entry("details"),
            key_label: Some("Name".into()),
            value_label: Some("Detail".into()),
        }));
        assert_eq!(details["component"], json!("KeyValueEntry"));
        assert_eq!(
            (&details["keyLabel"], &details["valueLabel"]),
            (&json!("Name"), &json!("Detail"))
        );
        let plain = round_trip(BuiltinComponent::KeyValueEntry(KeyValueEntry {
            entry: entry("details"),
            ..KeyValueEntry::default()
        }));
        assert!(plain.get("keyLabel").is_none());
    }
}
