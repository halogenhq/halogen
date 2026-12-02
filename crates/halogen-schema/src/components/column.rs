use serde::{Deserialize, Serialize};
use serde_json::Value;

#[cfg(test)]
use ts_rs::TS;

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
}

/// The color of the cells whose value is `value`, the column's value as the record carries it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct ValueColor {
    pub value: Value,
    pub color: Color,
}

#[cfg(test)]
pub(crate) fn column(name: &str) -> ColumnBase {
    ColumnBase {
        name: name.into(),
        label: name.into(),
        ..ColumnBase::default()
    }
}
