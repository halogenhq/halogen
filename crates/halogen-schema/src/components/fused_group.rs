use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{Breakpoints, ColumnSpan, Visibility};
use crate::Component;

/// Fields fused into one control under one label, such as a postal code and a city: they sit side
/// by side in one box, in its `columns`, each named by its own label for assistive technology
/// alone, and their errors show under the box together.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FusedGroup {
    /// The label of the fused fields.
    pub label: String,
    /// The columns that the fields share, at each breakpoint. Without them, the fields share one
    /// row.
    #[serde(default, skip_serializing_if = "Breakpoints::is_empty")]
    pub columns: Breakpoints<u8>,
    /// How many of its parent's grid columns the group spans. It defaults to all of them.
    #[serde(default, skip_serializing_if = "Breakpoints::is_empty")]
    pub column_span: Breakpoints<ColumnSpan>,
    /// The column of its parent's grid that the group starts at.
    #[serde(default, skip_serializing_if = "Breakpoints::is_empty")]
    pub column_start: Breakpoints<u8>,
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
                "columns": { "sm": 3 },
                "children": [{ "component": "TextInput", "name": "postal_code", "label": "Label", "required": false }],
            })
        );
    }
}
