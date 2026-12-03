use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{Breakpoints, EntryBase};
use crate::Component;

/// An entry that repeats its `children`, entries and layouts of them, once for each record that a
/// relation relates. The record carries, under its `name`, the [`EntryStates`](super::EntryStates)
/// of the children for each related record, in order.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct RepeatableEntry {
    /// The props every entry has.
    #[serde(flatten)]
    pub entry: EntryBase,
    /// The columns that each item lays its children out in.
    pub columns: Breakpoints<u8>,
    /// The columns that the items are laid out in. Without any, they stack.
    #[serde(default, skip_serializing_if = "Breakpoints::is_empty")]
    pub grid: Breakpoints<u8>,
    /// The entries and layouts that each item shows.
    pub children: Vec<Component>,
}

builtin!(RepeatableEntry);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::components::entry;
    use crate::tests::round_trip;
    use crate::{BuiltinComponent, TextEntry};

    #[test]
    fn round_trips_with_its_children() {
        let comments = round_trip(BuiltinComponent::RepeatableEntry(RepeatableEntry {
            entry: entry("comments"),
            columns: Breakpoints {
                sm: Some(2),
                ..Breakpoints::default()
            },
            grid: Breakpoints {
                lg: Some(2),
                ..Breakpoints::default()
            },
            children: vec![
                TextEntry {
                    entry: entry("body"),
                    ..TextEntry::default()
                }
                .into(),
            ],
        }));
        assert_eq!(comments["component"], json!("RepeatableEntry"));
        assert_eq!(
            (&comments["columns"], &comments["grid"]),
            (&json!({ "sm": 2 }), &json!({ "lg": 2 }))
        );
        assert_eq!(comments["children"][0]["component"], json!("TextEntry"));
        assert_eq!(comments["children"][0]["name"], json!("body"));
    }
}
