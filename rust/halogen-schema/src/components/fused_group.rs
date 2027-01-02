use serde::{Deserialize, Serialize};

use super::{ColumnSpan, Responsive, Visibility};
use crate::Component;

/// Fields fused into one control under one label, such as a postal code and a city: they sit side
/// by side in one box on one row of its `columns`, each named by its own label for assistive
/// technology alone, and their errors show under the box together. Where one row can't hold them,
/// they stack as separate fields.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FusedGroup {
    /// The label of the fused fields.
    pub label: String,
    /// A short note under the label.
    pub hint: Option<String>,
    /// HTML under the label in place of `hint`, which the server rendered from Markdown and
    /// sanitized.
    pub hint_html: Option<String>,
    /// Text shown under the box.
    pub helper_text: Option<String>,
    /// HTML shown under the box in place of `helper_text`, which the server rendered from Markdown
    /// and sanitized.
    pub helper_text_html: Option<String>,
    /// The columns of the fields' row. A count travels in its container steps, as a grid's does, and
    /// the row keeps the widest of them at every size, since a fused control never steps down.
    /// Without them, each field takes a column of the row.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub columns: Responsive<u8>,
    /// How many of its parent's grid columns the group spans. It defaults to all of them.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_span: Responsive<ColumnSpan>,
    /// The column of its parent's grid that the group starts at.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_start: Responsive<u8>,
    /// Where the group sits in its parent's grid's order: before the others below zero, after them above it.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_order: Responsive<i16>,
    /// When the group is hidden.
    #[serde(flatten)]
    pub visibility: Visibility,
    /// The fused fields.
    pub children: Vec<Component>,
}

builtin!(FusedGroup);
