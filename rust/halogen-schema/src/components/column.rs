use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{Alignment, ContainerSize, VerticalAlignment, is_false};
use crate::{Color, Icon};

/// The props every built-in column has.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ColumnBase {
    /// The column the cell shows, which is also the record's key.
    pub name: String,
    /// The header's text.
    pub label: String,
    /// Whether the header sorts the table by the column.
    pub sortable: bool,
    /// Whether the table's search looks in the column.
    pub searchable: bool,
    /// Whether the column has a search of its own under its header, `search_columns[name]=..`.
    #[serde(default, skip_serializing_if = "is_false")]
    pub searchable_individually: bool,
    /// Whether the user can hide and show the column.
    pub toggleable: bool,
    /// Whether a toggleable column starts hidden, until the user shows it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub toggled_hidden_by_default: bool,
    /// How the header and the cells align their content. It defaults to the start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alignment: Option<Alignment>,
    /// The column's CSS width, as in `"1%"` or `"12rem"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<String>,
    /// The size of the table's container from which the column shows. Below it, the column is hidden.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visible_from: Option<ContainerSize>,
    /// Text shown on hover or focus of the header.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub header_tooltip: Option<String>,
    /// Whether the header wraps onto more lines rather than widen the column.
    #[serde(default, skip_serializing_if = "is_false")]
    pub wrap_header: bool,
    /// Where the cells' content sits within the height of their rows. It defaults to the middle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vertical_alignment: Option<VerticalAlignment>,
    /// Whether the column takes the width that the others leave, in the table and in a split.
    #[serde(default, skip_serializing_if = "is_false")]
    pub grow: bool,
    /// The place the column takes on the card that shows a record where the table's container is
    /// too narrow for its rows. Without one, the card leaves the column out, and the record's page
    /// shows it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<CardRole>,
}

/// The place a column takes on a record's card, which shows the few values that tell records apart,
/// so that a phone shows five to seven of them at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CardRole {
    /// The card's heading, which opens the record.
    Title,
    /// A line of text under the title.
    Description,
    /// A badge at the card's end, beside the title.
    Badge,
    /// A short value in the row of facts at the card's foot.
    Meta,
}

/// The key under which a list's row carries its cells' [`CellState`]s, by column name. No model
/// column can be named so.
pub const CELL_STATES: &str = "$cells";

/// What a column's closures, such as `tooltip_with` or an editable column's `disabled_with`, give one
/// record's cell. The list's row carries it under [`CELL_STATES`], and it wins over the column's own
/// props.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CellState {
    /// The text shown on hover or focus of the cell.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tooltip: Option<String>,
    /// The color of the cell's value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Color>,
    /// The icon of the cell's value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    /// The text shown, smaller, below the value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Whether an editable column's control is disabled in this record's cell, whose write the
    /// server refuses.
    #[serde(default, skip_serializing_if = "is_false")]
    pub disabled: bool,
    /// The words of the cell's value where the column's own options don't hold them, as the title
    /// of the related record that a relationship select column's value keys.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The URL that the cell's value links to, in place of the row's link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

impl CellState {
    /// Whether no closure gave the cell anything.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// The color of the cells whose value is `value`, the column's value as the record carries it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ValueColor {
    /// The value, as the record carries it.
    pub value: Value,
    /// The color of the cells with the value.
    pub color: Color,
}

/// The text shown for the cells whose value is `value`, the column's value as the record carries it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ValueLabel {
    /// The value, as the record carries it.
    pub value: Value,
    /// The text shown for the value.
    pub label: String,
}

#[cfg(test)]
pub(crate) fn column(name: &str) -> ColumnBase {
    ColumnBase {
        name: name.into(),
        label: name.into(),
        ..ColumnBase::default()
    }
}
