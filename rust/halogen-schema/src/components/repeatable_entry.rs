use serde::{Deserialize, Serialize};

use super::{Alignment, EntryBase, Responsive, is_false};
use crate::Component;

/// An entry that repeats its `children`, entries and layouts of them, once for each item: each record
/// that a relation relates, or each item of a list column. The record carries, under its `name`, the
/// [`EntryStates`](super::EntryStates) of the children for each item, in order. With `table`, the
/// items are the rows of a table, whose cells are the children.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepeatableEntry {
    /// The props every entry has.
    #[serde(flatten)]
    pub entry: EntryBase,
    /// The columns that each item lays its children out in.
    pub columns: Responsive<u8>,
    /// The columns that the items are laid out in. Without any, they stack.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub grid: Responsive<u8>,
    /// The entries and layouts that each item shows.
    pub children: Vec<Component>,
    /// The columns of the table that the items are the rows of, one for each child in order.
    /// Without any, each item is a card of its own.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub table: Vec<RepeatableEntryColumn>,
    /// `false` when the items show without the card around each of them.
    pub contained: Option<bool>,
}

/// A column of a [`RepeatableEntry`]'s table, which heads the cells of one of its children.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepeatableEntryColumn {
    /// The column's header.
    pub label: String,
    /// Whether the header is only read out to screen readers.
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden_header_label: bool,
    /// Whether a long header wraps onto more lines.
    #[serde(default, skip_serializing_if = "is_false")]
    pub wrap_header: bool,
    /// How the header and its cells align. It defaults to the start.
    pub alignment: Option<Alignment>,
    /// The column's width, as a CSS length such as `12rem`.
    pub width: Option<String>,
}

builtin!(RepeatableEntry);
