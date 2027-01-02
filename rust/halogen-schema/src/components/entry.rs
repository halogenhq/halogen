use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::{Alignment, Color, ColumnSpan, Responsive, is_false};
use crate::{Action, Icon, IconNodes, Operation, RecordActionState};

/// The props every built-in entry has. An entry shows a value of the record and writes nothing: the
/// record carries the value under its `name`, and [`EntryStates`] its URL.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryBase {
    /// The key of the entry's value in the record.
    pub name: String,
    /// The label, above the value or beside it.
    pub label: String,
    /// Whether the label is only read out to screen readers.
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden_label: bool,
    /// Whether the label sits beside the value rather than above it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub inline_label: bool,
    /// The pages that leave the entry out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hidden_on: Vec<Operation>,
    /// Text shown when the entry has no value, as on the create page.
    pub placeholder: Option<String>,
    /// Text shown under the value.
    pub helper_text: Option<String>,
    /// Text shown on hover or focus of the value.
    pub tooltip: Option<String>,
    /// How the value aligns. It defaults to the start.
    pub alignment: Option<Alignment>,
    /// Whether the entry's URL, when the record gives it one, opens in a new tab.
    #[serde(default, skip_serializing_if = "is_false")]
    pub open_url_in_new_tab: bool,
    /// How many of its grid's columns the component spans, which defaults to what its grid sets.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_span: Responsive<ColumnSpan>,
    /// The column of its grid that the component starts at.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_start: Responsive<u8>,
    /// Where the component sits in its grid's order: before the others below zero, after them above it.
    #[serde(default, skip_serializing_if = "Responsive::is_empty")]
    pub column_order: Responsive<i16>,
    /// The action whose button follows the value. Absent on a record that doesn't offer it to the user.
    pub suffix_action: Option<Box<EntryAction>>,
}

/// An action that an entry shows beside its value, with what it is on the record that the page shows.
/// The View page receives its state; anywhere else, it has none, and the action doesn't show.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EntryAction {
    /// The action, as the user may see it.
    pub action: Action,
    /// What the action is on the record. None where no record is, as in the resource's schema.
    pub state: Option<RecordActionState>,
}

/// What an entry's closures, such as `tooltip_with`, give one record's value. The record carries it under
/// [`ENTRY_STATES`](crate::ENTRY_STATES), and it wins over the entry's own props.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EntryState {
    /// The color of the value, in place of the entry's colors by value.
    pub color: Option<Color>,
    /// The icon of the value, in place of the entry's icons by value.
    pub icon: Option<Icon>,
    /// The text shown on hover or focus of the value.
    pub tooltip: Option<String>,
}

/// What a record's entries show: their values, and the URLs that those with one link to, by entry
/// name. A lazy section of an infolist loads its entries' states as one prop.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryStates {
    /// The entries' values, by entry name, with their content locales, maximums, currencies, peeks
    /// and states, under [`RECORD_LOCALES`](crate::RECORD_LOCALES), [`MAX_VALUES`](crate::MAX_VALUES),
    /// [`CURRENCIES`](crate::CURRENCIES), [`PEEKS`](crate::PEEKS) and [`ENTRY_STATES`](crate::ENTRY_STATES).
    pub values: Map<String, Value>,
    /// The URLs that the entries link to, by entry name.
    pub urls: BTreeMap<String, String>,
    /// The drawings of the icons that the values of the icon entries name, and of those that the entries have on the
    /// record.
    #[serde(default, skip_serializing_if = "IconNodes::is_empty")]
    pub icon_nodes: IconNodes,
}

#[cfg(test)]
pub(crate) fn entry(name: &str) -> EntryBase {
    EntryBase {
        name: name.into(),
        label: "Label".into(),
        ..EntryBase::default()
    }
}
