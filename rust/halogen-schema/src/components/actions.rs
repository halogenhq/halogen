use serde::{Deserialize, Serialize};

use super::{ColumnSpan, FormAction, Responsive, Visibility};

/// A row of actions among a form's components, such as a button under the address fields that fills
/// the venue's place on the map. It writes nothing.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Actions {
    /// The actions, in order.
    pub actions: Vec<FormAction>,
    /// How many of its parent's grid columns the row spans. It defaults to all of them.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_span: Responsive<ColumnSpan>,
    /// The column of its parent's grid that the row starts at.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_start: Responsive<u8>,
    /// Where the row sits in its parent's grid's order: before the others below zero, after them above it.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_order: Responsive<i16>,
    /// When the row is hidden.
    #[serde(flatten)]
    pub visibility: Visibility,
}

builtin!(Actions);
