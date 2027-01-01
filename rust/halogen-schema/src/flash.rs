use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::props::FileDetails;
use crate::{IconNodes, Notification, UndoneRun};

/// The flash data a page receives after a redirect, by key.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Flash {
    /// The toasts to show, in the order the request sent them, such as a save's "Created" and the
    /// toast of the resource's `after_create` hook beside it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub toasts: Vec<Notification>,
    /// The drawings of the icons that the toasts name.
    #[serde(default, skip_serializing_if = "IconNodes::is_empty")]
    pub icon_nodes: IconNodes,
    /// The save that another save overtook, which the form merges.
    pub conflict: Option<Conflict>,
    /// The file that an action's run made, which the page opens over itself when it names a `viewer`
    /// and downloads otherwise.
    pub file: Option<FileDetails>,
    /// The URL that an action's run opens in a new tab, while the page stays.
    pub open_url: Option<String>,
    /// The option of the related record that a select's option form created or edited, which the
    /// select chooses or relabels.
    pub option: Option<crate::SelectOption>,
    /// The recovery codes that setting app authentication up, or replacing the codes, just made,
    /// which the page shows this once.
    pub recovery_codes: Option<Vec<String>>,
    /// The values that an action's run reveals, which the page shows this once in a dialog.
    pub revealed_values: Option<RevealedValues>,
    /// The assistant's call whose run the request undid, which the open conversation marks.
    pub undone: Option<UndoneCall>,
}

/// A call of the assistant whose run the user undid.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UndoneCall {
    /// The conversation that the call belongs to.
    pub conversation_id: String,
    /// The call, as its message names it.
    pub tool_call_id: String,
    /// What the undo did with the records of the call's run.
    pub undone: UndoneRun,
}

/// A save that another user's save overtook: nothing was written, and the form merges the current
/// values of the record, or of the page, field by field.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Conflict {
    /// The current values of the fields that the form shows, by column.
    pub theirs: Map<String, Value>,
    /// The current version, which the next save sends in `If-Match`.
    pub version: String,
}

/// The values that an action's run shows once, such as a key that it just made. Nothing keeps them:
/// no notification, log or answer to a program has them, and neither does the next page.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevealedValues {
    /// The dialog's title.
    pub title: String,
    /// The sentence under the title, in place of the one that asks the user to copy the values now.
    pub description: Option<String>,
    /// The values, in order.
    pub values: Vec<RevealedValue>,
}

/// A value that an action's run reveals, beside a button that copies it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevealedValue {
    /// What the value is, such as "API key".
    pub label: String,
    /// The value.
    pub value: String,
}
