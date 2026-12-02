use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::ColumnSpan;
use crate::Component;

/// Lays out components in `columns` columns, on screens wide enough for them. Each component
/// spans one column unless it sets its `columnSpan`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Grid {
    pub columns: u8,
    /// How many of its parent's grid columns the grid spans. It defaults to all of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub column_span: Option<ColumnSpan>,
    pub children: Vec<Component>,
}

builtin!(Grid);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::components::field::field;
    use crate::tests::round_trip;
    use crate::{BuiltinComponent, FieldBase, Section, TextInput};

    #[test]
    fn round_trips_with_nested_children() {
        let grid = BuiltinComponent::Grid(Grid {
            columns: 3,
            column_span: Some(ColumnSpan::Columns(2)),
            children: vec![
                TextInput {
                    field: FieldBase {
                        column_span: Some(ColumnSpan::Columns(2)),
                        ..field("title")
                    },
                    ..TextInput::default()
                }
                .into(),
                Section {
                    heading: "Inner".into(),
                    ..Section::default()
                }
                .into(),
            ],
        });
        let json = round_trip(grid.clone());
        assert_eq!(
            json,
            json!({
                "component": "Grid",
                "columns": 3,
                "columnSpan": 2,
                "children": [
                    { "component": "TextInput", "name": "title", "label": "Label", "required": false, "columnSpan": 2 },
                    { "component": "Section", "heading": "Inner", "children": [] },
                ],
            })
        );
        assert_eq!(serde_json::to_value(Component::from(grid)).unwrap(), json);
    }
}
