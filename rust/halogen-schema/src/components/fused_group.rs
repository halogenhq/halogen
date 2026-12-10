use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{ColumnSpan, Responsive, Visibility};
use crate::Component;

/// Fields fused into one control under one label, such as a postal code and a city: they sit side
/// by side in one box on one row of its `columns`, each named by its own label for assistive
/// technology alone, and their errors show under the box together. Where one row can't hold them,
/// they stack as separate fields.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FusedGroup {
    /// The label of the fused fields.
    pub label: String,
    /// The columns of the fields' row. A count travels in its container steps, as a grid's does, and
    /// the row keeps the widest of them at every size, since a fused control never steps down.
    /// Without them, each field takes a column of the row.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub columns: Responsive<u8>,
    /// How many of its parent's grid columns the group spans. It defaults to all of them.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_span: Responsive<ColumnSpan>,
    /// The column of its parent's grid that the group starts at.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_start: Responsive<u8>,
    /// Where the group sits in its parent's grid's order: before the others below zero, after them above it.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_order: Responsive<i16>,
    /// When the group is hidden.
    #[serde(flatten)]
    pub visibility: Visibility,
    /// The fused fields.
    pub children: Vec<Component>,
}

builtin!(FusedGroup);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::components::field::field;
    use crate::tests::round_trip;
    use crate::{BuiltinComponent, TextInput};

    #[test]
    fn round_trips_with_its_fields() {
        let group = round_trip(BuiltinComponent::FusedGroup(FusedGroup {
            label: "Postal code and city".into(),
            columns: 3.into(),
            children: vec![
                TextInput {
                    field: field("postal_code"),
                    ..TextInput::default()
                }
                .into(),
            ],
            ..FusedGroup::default()
        }));
        assert_eq!(
            group,
            json!({
                "component": "FusedGroup",
                "label": "Postal code and city",
                "columns": { "default": 3 },
                "children": [{ "component": "TextInput", "name": "postal_code", "label": "Label", "required": false }],
            })
        );
    }
}
