use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{ColumnSpan, Responsive, Visibility, is_false};
use crate::Component;

/// Lays out components in as many columns as `columns` sets for the width of its container, and in
/// one column below the first size that sets them. Each component spans one column unless it sets its
/// `columnSpan`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Grid {
    /// The columns that the grid lays its children out in.
    pub columns: Responsive<u8>,
    /// How many of its parent's grid columns the grid spans. It defaults to all of them.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_span: Responsive<ColumnSpan>,
    /// The column of its parent's grid that the grid starts at.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_start: Responsive<u8>,
    /// Where the grid sits in its parent's grid's order: before the others below zero, after them above it.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_order: Responsive<i16>,
    /// When the grid is hidden.
    #[serde(flatten)]
    pub visibility: Visibility,
    /// Whether the fields inside put their labels beside their inputs, unless a nested layout says
    /// otherwise, from the `sm` container size up.
    #[serde(default, skip_serializing_if = "is_false")]
    pub inline_label: bool,
    /// The fields and layouts inside the grid.
    pub children: Vec<Component>,
}

builtin!(Grid);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::ContainerSize;
    use crate::components::field::field;
    use crate::tests::round_trip;
    use crate::{BuiltinComponent, FieldBase, Section, TextInput};

    #[test]
    fn round_trips_with_nested_children() {
        let grid = BuiltinComponent::Grid(Grid {
            columns: Responsive::new(1).at(ContainerSize::Md, 3),
            column_span: ColumnSpan::Full.into(),
            column_start: Responsive::default(),
            column_order: Responsive::default(),
            visibility: Visibility::default(),
            inline_label: false,
            children: vec![
                TextInput {
                    field: FieldBase {
                        column_span: 2.into(),
                        column_start: Responsive::default().at(ContainerSize::Lg, 2),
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
                "columns": { "default": 1, "md": 3 },
                "columnSpan": { "default": "full" },
                "children": [
                    {
                        "component": "TextInput",
                        "name": "title",
                        "label": "Label",
                        "required": false,
                        "columnSpan": { "default": 2 },
                        "columnStart": { "lg": 2 },
                    },
                    { "component": "Section", "heading": "Inner", "children": [] },
                ],
            })
        );
        assert_eq!(serde_json::to_value(Component::from(grid)).unwrap(), json);
    }
}
