use serde::{Deserialize, Serialize};

use super::{ColumnSpan, Responsive, Visibility, is_false};
use crate::Component;

/// A range of dates, or of dates and times, that one calendar picks from its start to its end: one
/// control over two fields, the two [`DateTimePicker`](super::DateTimePicker)s of its `children`, each
/// of which writes its own column as a picker does. Its fields carry its expressions too, so that a
/// range it hides submits neither of them.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DateRangePicker {
    /// The label of the range, which names its group of inputs.
    pub label: String,
    /// Whether the label is only read out to screen readers.
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden_label: bool,
    /// Text shown under the inputs.
    pub helper_text: Option<String>,
    /// How many of its parent's grid columns the range spans.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_span: Responsive<ColumnSpan>,
    /// The column of its parent's grid that the range starts at.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_start: Responsive<u8>,
    /// Where the range sits in its parent's grid's order: before the others below zero, after them above it.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_order: Responsive<i16>,
    /// When the range is hidden.
    #[serde(flatten)]
    pub visibility: Visibility,
    /// The picker of the start, then the picker of the end.
    pub children: Vec<Component>,
}

builtin!(DateRangePicker);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::components::field::field;
    use crate::tests::round_trip;
    use crate::{BuiltinComponent, DateTimePicker};

    #[test]
    fn round_trips() {
        let picker = |name: &str| {
            DateTimePicker {
                field: field(name),
                minutes_step: Some(15),
                ..DateTimePicker::default()
            }
            .into()
        };
        let range = round_trip(BuiltinComponent::DateRangePicker(DateRangePicker {
            label: "Schedule".into(),
            children: vec![picker("starts_at"), picker("ends_at")],
            ..DateRangePicker::default()
        }));
        assert_eq!(range["component"], json!("DateRangePicker"));
        assert_eq!(range["label"], json!("Schedule"));
        assert_eq!(range["children"][1]["name"], json!("ends_at"));
        assert_eq!(range["children"][0]["minutesStep"], json!(15));
        for absent in [
            "helperText",
            "hiddenLabel",
            "columnSpan",
            "columnStart",
            "hiddenOn",
            "visibleWhen",
        ] {
            assert!(range.get(absent).is_none(), "{absent}");
        }
    }
}
