use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{IconNodes, Notification, SelectOption};

/// What a live field's `after_state_updated` or a wizard step's `after_validation` changed in its
/// form, which the form merges into what the user sees: the values it set, and what it changed in
/// how the page shows each field.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FormStatePatch {
    /// The values set, by field, or by the path of an item's field, as the fields submit them.
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub state: Map<String, Value>,
    /// What changed in how the page shows each field, by field, or by the path of an item's field, as
    /// `sections.1.data.title`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub fields: BTreeMap<String, FieldPatch>,
    /// The lists that the hook added items to or removed some from, by field, or by the path of an
    /// item's list: each names its items in order, by the place that an item had before, or `None` for
    /// an added one, which starts at its fields' defaults. The paths here, in `state` and in `fields`
    /// name an item by its place after.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub items: BTreeMap<String, Vec<Option<usize>>>,
    /// The drawings of the icons that the fields' options name.
    #[serde(default, skip_serializing_if = "IconNodes::is_empty")]
    pub icon_nodes: IconNodes,
}

/// What a live field's `after_state_updated` changed in how the page shows one field. A key that it
/// left out keeps what the schema and the field's expressions show.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FieldPatch {
    /// The options that the select offers.
    pub options: Option<Vec<SelectOption>>,
    /// Whether the page hides the field.
    pub hidden: Option<bool>,
    /// Whether the page shows the field required.
    pub required: Option<bool>,
    /// Whether the page shows the field disabled.
    pub disabled: Option<bool>,
}

/// What a form action that ran on the server answers: what it changed in the form, which the form
/// merges as a live field's patch, and the toast it shows and the page it leads to, if any.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FormActionResult {
    /// What the action changed in the form.
    #[serde(flatten)]
    pub patch: FormStatePatch,
    /// The toast to show.
    pub notification: Option<Notification>,
    /// The page to go to, which the form leaves as an unsaved form is left.
    pub redirect: Option<String>,
}
