use serde::{Deserialize, Serialize};
use serde_json::{Number, Value};

use super::{ColumnBase, EntryBase};
use crate::Color;

/// A column that shows a number as a bar that fills as the value nears its maximum, beside both as
/// text, as "6 of 80". A value above the maximum fills the bar and one below zero leaves it empty, and
/// the text keeps the value as it is.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressColumn {
    /// The props every column has.
    #[serde(flatten)]
    pub column: ColumnBase,
    /// The value that fills the bar, when every record has the same. A maximum of the record's own
    /// arrives in its `$maxValues`, which wins. Without a maximum above zero, the column shows its
    /// value and no bar.
    pub max_value: Option<Number>,
    /// The color of the bar, or with `thresholds`, of the bar below the lowest. Without either, the
    /// bar is `primary`, and `success` once it is full.
    pub color: Option<Color>,
    /// The colors of the bar from a share of its maximum up, where the highest that the value reaches
    /// wins.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub thresholds: Vec<ProgressThreshold>,
    /// The text shown for a blank value.
    pub placeholder: Option<String>,
}

builtin_column!(ProgressColumn);

/// An entry that shows a number as a [`ProgressColumn`] does.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressEntry {
    /// The props every entry has.
    #[serde(flatten)]
    pub entry: EntryBase,
    /// The value that fills the bar, when every record has the same. A maximum of the record's own
    /// arrives in its `$maxValues`, which wins. Without a maximum above zero, the entry shows its value
    /// and no bar.
    pub max_value: Option<Number>,
    /// The color of the bar, or with `thresholds`, of the bar below the lowest. Without either, the
    /// bar is `primary`, and `success` once it is full.
    pub color: Option<Color>,
    /// The colors of the bar from a share of its maximum up, where the highest that the value reaches
    /// wins.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub thresholds: Vec<ProgressThreshold>,
}

builtin!(ProgressEntry);

/// The color of a progress bar from a share of its maximum up.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProgressThreshold {
    /// The share of the maximum, in percent, from which the bar takes the color.
    pub from: u16,
    /// The color of the bar.
    pub color: Color,
}

/// The target of a stat's value, which a bar under the value fills toward, as a [`ProgressColumn`]'s
/// does.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatProgress {
    /// The target, a number or the text of an exact one, which the renderer formats as the value.
    /// Without one above zero, the stat shows no bar.
    pub max_value: Option<Value>,
    /// The colors of the bar from a share of its maximum up, where the highest that the value reaches
    /// wins.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub thresholds: Vec<ProgressThreshold>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::components::column::column;
    use crate::components::entry;
    use crate::tests::round_trip;
    use crate::{BuiltinColumn, BuiltinComponent};

    #[test]
    fn round_trips() {
        let seats = round_trip(BuiltinColumn::ProgressColumn(ProgressColumn {
            column: column("reserved_seats"),
            max_value: Some(80.into()),
            thresholds: vec![ProgressThreshold {
                from: 100,
                color: Color::Danger,
            }],
            ..ProgressColumn::default()
        }));
        assert_eq!(
            (&seats["component"], &seats["maxValue"]),
            (&json!("ProgressColumn"), &json!(80))
        );
        assert_eq!(seats["thresholds"], json!([{ "from": 100, "color": "danger" }]));
        for absent in ["color", "placeholder"] {
            assert!(seats.get(absent).is_none(), "{absent}");
        }

        let entry = round_trip(BuiltinComponent::ProgressEntry(ProgressEntry {
            entry: entry("reserved_seats"),
            color: Some(Color::Info),
            ..ProgressEntry::default()
        }));
        assert_eq!(
            (&entry["component"], &entry["color"]),
            (&json!("ProgressEntry"), &json!("info"))
        );
        for absent in ["maxValue", "thresholds"] {
            assert!(entry.get(absent).is_none(), "{absent}");
        }
    }
}
