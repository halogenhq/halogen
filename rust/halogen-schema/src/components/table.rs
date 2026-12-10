use serde::{Deserialize, Serialize};
use serde_json::Value;

#[cfg(test)]
use ts_rs::TS;

use super::{Alignment, ContainerSize, is_false};

/// The key under which a list's row carries the [`Color`](crate::Color) that its table's
/// `record_color` gives the record, which tints the row. No model column can be named so.
pub const RECORD_COLOR: &str = "$color";

/// A part of a table's columns layout, which lays each record out as a card of its columns rather
/// than as a row of cells: a column, or a layout of parts, as Filament's `Split`, `Stack` and `Panel`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ColumnLayout {
    /// The table's column of this name.
    Column {
        /// The column's name, as the table's `columns` hold it.
        name: String,
    },
    /// Its parts side by side, from `from` up, and stacked below it.
    Split {
        /// The parts, in order.
        components: Vec<ColumnLayout>,
        /// The size of their container from which the parts sit side by side. Without one, they always do.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        from: Option<ContainerSize>,
    },
    /// Its parts one above the other.
    Stack {
        /// The parts, in order.
        components: Vec<ColumnLayout>,
        /// How the parts align across the stack. It defaults to the start.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        alignment: Option<Alignment>,
    },
    /// Its parts on a surface of their own, below the record's other parts, which the user may
    /// collapse when it is collapsible.
    Panel {
        /// The parts, in order.
        components: Vec<ColumnLayout>,
        /// Whether a button collapses and expands the panel.
        #[serde(default, skip_serializing_if = "is_false")]
        collapsible: bool,
        /// Whether a collapsible panel starts collapsed.
        #[serde(default, skip_serializing_if = "is_false")]
        collapsed: bool,
    },
}

/// A heading over some of a table's columns, which shows above their own headers.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ColumnGroup {
    /// The heading's text.
    pub label: String,
    /// The names of the columns under the heading, in order.
    pub columns: Vec<String>,
    /// How the heading aligns over its columns. It defaults to the center.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alignment: Option<Alignment>,
    /// Whether the heading wraps onto more lines rather than widen its columns.
    #[serde(default, skip_serializing_if = "is_false")]
    pub wrap_header: bool,
}

/// Where a cell's content sits within the height of its row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum VerticalAlignment {
    /// At the top of the row.
    Start,
    /// In the middle of the row, the default.
    Center,
    /// At the bottom of the row.
    End,
}

/// What a click on a table's row does. A table whose rows do nothing is `without_record_url`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum RecordClick {
    /// Opens the row's URL: the record's edit page, its View page, or the table's `record_url`.
    Page,
    /// Selects the row, or clears its selection.
    Select,
    /// Expands the row to the table's expansion, or collapses it.
    Expand,
    /// Opens the record's View page in a modal over the list.
    Preview,
}

/// A host's component in the place of a table's empty state, by the name that its asset module
/// registers it under, as a render hook's component.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct EmptyStateComponent {
    /// The name that the asset module registers the component under.
    pub component: String,
    /// What the component receives as `props`.
    pub props: Value,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::tests::round_trip;

    #[test]
    fn a_layout_round_trips_as_its_parts() {
        let layout = round_trip(vec![
            ColumnLayout::Split {
                components: vec![
                    ColumnLayout::Column { name: "photos".into() },
                    ColumnLayout::Stack {
                        components: vec![ColumnLayout::Column { name: "name".into() }],
                        alignment: Some(Alignment::End),
                    },
                ],
                from: Some(ContainerSize::Md),
            },
            ColumnLayout::Panel {
                components: vec![ColumnLayout::Column { name: "email".into() }],
                collapsible: true,
                collapsed: false,
            },
        ]);
        assert_eq!(
            layout,
            json!([
                {
                    "type": "split",
                    "components": [
                        { "type": "column", "name": "photos" },
                        { "type": "stack", "components": [{ "type": "column", "name": "name" }], "alignment": "end" },
                    ],
                    "from": "md",
                },
                { "type": "panel", "components": [{ "type": "column", "name": "email" }], "collapsible": true },
            ])
        );
    }

    #[test]
    fn a_column_group_and_the_row_options_round_trip() {
        let group = round_trip(ColumnGroup {
            label: "Publishing".into(),
            columns: vec!["published".into(), "published_at".into()],
            ..ColumnGroup::default()
        });
        assert_eq!(
            group,
            json!({ "label": "Publishing", "columns": ["published", "published_at"] })
        );
        assert_eq!(round_trip(RecordClick::Preview), json!("preview"));
        assert_eq!(round_trip(VerticalAlignment::Start), json!("start"));
    }
}
