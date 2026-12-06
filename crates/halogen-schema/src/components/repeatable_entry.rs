use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{Alignment, Breakpoints, EntryBase, is_false};
use crate::Component;

/// An entry that repeats its `children`, entries and layouts of them, once for each item: each record
/// that a relation relates, or each item of a list column. The record carries, under its `name`, the
/// [`EntryStates`](super::EntryStates) of the children for each item, in order. With `table`, the
/// items are the rows of a table, whose cells are the children.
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
    /// The columns of the table that the items are the rows of, one for each child in order.
    /// Without any, each item is a card of its own.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub table: Vec<RepeatableEntryColumn>,
    /// `false` when the items show without the card around each of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contained: Option<bool>,
}

/// A column of a [`RepeatableEntry`]'s table, which heads the cells of one of its children.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct RepeatableEntryColumn {
    /// The column's header.
    pub label: String,
    /// Whether the header is only read out to screen readers.
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden_header_label: bool,
    /// Whether a long header wraps onto more lines.
    #[serde(default, skip_serializing_if = "is_false")]
    pub wrap_header: bool,
    /// How the header and its cells align. It defaults to the start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alignment: Option<Alignment>,
    /// The column's width, as a CSS length such as `12rem`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<String>,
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
            ..RepeatableEntry::default()
        }));
        assert_eq!(comments["component"], json!("RepeatableEntry"));
        assert_eq!(
            (&comments["columns"], &comments["grid"]),
            (&json!({ "sm": 2 }), &json!({ "lg": 2 }))
        );
        assert_eq!(comments["children"][0]["component"], json!("TextEntry"));
        assert_eq!(comments["children"][0]["name"], json!("body"));
        assert!(comments.get("table").is_none() && comments.get("contained").is_none());
    }

    #[test]
    fn a_table_round_trips_with_its_columns() {
        let speakers = round_trip(BuiltinComponent::RepeatableEntry(RepeatableEntry {
            entry: entry("speakers"),
            table: vec![
                RepeatableEntryColumn {
                    label: "Name".into(),
                    width: Some("12rem".into()),
                    ..RepeatableEntryColumn::default()
                },
                RepeatableEntryColumn {
                    label: "Minutes".into(),
                    alignment: Some(Alignment::End),
                    hidden_header_label: true,
                    wrap_header: true,
                    ..RepeatableEntryColumn::default()
                },
            ],
            contained: Some(false),
            ..RepeatableEntry::default()
        }));
        assert_eq!(
            speakers["table"],
            json!([
                { "label": "Name", "width": "12rem" },
                { "label": "Minutes", "hiddenHeaderLabel": true, "wrapHeader": true, "alignment": "end" },
            ])
        );
        assert_eq!(speakers["contained"], json!(false));
    }
}
