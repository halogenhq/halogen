use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{Breakpoints, ColumnSpan, Visibility, is_false};
use crate::Component;

/// Lays out components in as many columns as `columns` sets for the width of the screen, and in one
/// column below its first breakpoint. Each component spans one column unless it sets its
/// `columnSpan`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Grid {
    /// The columns that the grid lays its children out in.
    pub columns: Breakpoints<u8>,
    /// How many of its parent's grid columns the grid spans. It defaults to all of them.
    #[serde(default, skip_serializing_if = "Breakpoints::is_empty")]
    pub column_span: Breakpoints<ColumnSpan>,
    /// The column of its parent's grid that the grid starts at.
    #[serde(default, skip_serializing_if = "Breakpoints::is_empty")]
    pub column_start: Breakpoints<u8>,
    /// When the grid is hidden.
    #[serde(flatten)]
    pub visibility: Visibility,
    /// Whether the fields inside put their labels beside their inputs, unless a nested layout says
    /// otherwise, from the `sm` breakpoint up.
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
    use crate::components::field::field;
    use crate::tests::round_trip;
    use crate::{BuiltinComponent, FieldBase, Section, TextInput};

    #[test]
    fn round_trips_with_nested_children() {
        let grid = BuiltinComponent::Grid(Grid {
            columns: Breakpoints {
                default: Some(1),
                md: Some(3),
                ..Breakpoints::default()
            },
            column_span: ColumnSpan::Full.into(),
            column_start: Breakpoints::default(),
            visibility: Visibility::default(),
            inline_label: false,
            children: vec![
                TextInput {
                    field: FieldBase {
                        column_span: 2.into(),
                        column_start: Breakpoints {
                            lg: Some(2),
                            ..Breakpoints::default()
                        },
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
                "columnSpan": { "sm": "full" },
                "children": [
                    {
                        "component": "TextInput",
                        "name": "title",
                        "label": "Label",
                        "required": false,
                        "columnSpan": { "sm": 2 },
                        "columnStart": { "lg": 2 },
                    },
                    { "component": "Section", "heading": "Inner", "children": [] },
                ],
            })
        );
        assert_eq!(serde_json::to_value(Component::from(grid)).unwrap(), json);
    }
}
