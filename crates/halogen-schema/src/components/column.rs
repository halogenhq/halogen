use serde::{Deserialize, Serialize};
use serde_json::Value;

#[cfg(test)]
use ts_rs::TS;

use super::{Alignment, Breakpoint, is_false};
use crate::Color;

/// The props every built-in column has.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ColumnBase {
    /// The column the cell shows, which is also the record's key.
    pub name: String,
    pub label: String,
    pub sortable: bool,
    pub searchable: bool,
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
    /// The breakpoint from which the column shows. Below it, the column is hidden.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visible_from: Option<Breakpoint>,
    /// Text shown on hover or focus of the header.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub header_tooltip: Option<String>,
}

/// The color of the cells whose value is `value`, the column's value as the record carries it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct ValueColor {
    pub value: Value,
    pub color: Color,
}

/// The text shown for the cells whose value is `value`, the column's value as the record carries it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct ValueLabel {
    pub value: Value,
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
