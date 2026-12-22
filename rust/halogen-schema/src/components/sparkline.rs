use serde::{Deserialize, Serialize};

use super::{ColumnBase, EntryBase, is_false};
use crate::Color;

/// A column that draws the record's values, an array of numbers in the order of time, such as a
/// section's posts per week, as a line without axes. Its text alternative gives the lowest, the highest
/// and the last value. `null` and an empty array show the placeholder.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SparklineColumn {
    /// The props every column has.
    #[serde(flatten)]
    pub column: ColumnBase,
    /// The color of the line, `primary` unless set.
    pub color: Option<Color>,
    /// The text shown for a record without values.
    pub placeholder: Option<String>,
    /// Whether the values are ones that the server loads apart from the record, which the cell shows a
    /// placeholder for until the page's `lazyStates` holds them.
    #[serde(default, skip_serializing_if = "is_false")]
    pub lazy: bool,
}

builtin_column!(SparklineColumn);

/// An entry that draws the record's values, an array of numbers, as a [`SparklineColumn`] does.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SparklineEntry {
    /// The props every entry has.
    #[serde(flatten)]
    pub entry: EntryBase,
    /// The color of the line, `primary` unless set.
    pub color: Option<Color>,
}

builtin!(SparklineEntry);
