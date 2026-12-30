use serde::{Deserialize, Serialize};

use super::{ColumnSpan, Responsive, Visibility, is_false};
use crate::Component;

/// Lays out components in as many columns as `columns` sets for the width of its container, and in
/// one column below the first size that sets them. Each component spans one column unless it sets its
/// `columnSpan`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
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
