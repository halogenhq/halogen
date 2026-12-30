use serde::{Deserialize, Serialize};

use super::EntryBase;

/// An entry that shows a JSON object of text, or a list of `[key, value]` pairs in their order, as a table,
/// one row per pair.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyValueEntry {
    /// The props every entry has.
    #[serde(flatten)]
    pub entry: EntryBase,
    /// The heading of the keys' column. The renderer's default is the catalog's.
    pub key_label: Option<String>,
    /// The heading of the values' column. The renderer's default is the catalog's.
    pub value_label: Option<String>,
}

builtin!(KeyValueEntry);
