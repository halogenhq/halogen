use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{Notification, SelectOption};

/// What a live field's `after_state_updated` or a wizard step's `after_validation` changed in its
/// form, which the form merges into what the user sees: the values it set, and what it changed in
/// how the page shows each field.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FormStatePatch {
    /// The values set, by field, or by the path of an item's field, as the fields submit them.
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub state: Map<String, Value>,
    /// What changed in how the page shows each field, by field, or by the path of an item's field, as
    /// `sections.1.data.title`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub fields: BTreeMap<String, FieldPatch>,
}

/// What a live field's `after_state_updated` changed in how the page shows one field. A key that it
/// left out keeps what the schema and the field's expressions show.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FieldPatch {
    /// The options that the select offers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<SelectOption>>,
    /// Whether the page hides the field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    /// Whether the page shows the field required.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// Whether the page shows the field disabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disabled: Option<bool>,
}

/// What a form action that ran on the server answers: what it changed in the form, which the form
/// merges as a live field's patch, and the toast it shows and the page it leads to, if any.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FormActionResult {
    /// What the action changed in the form.
    #[serde(flatten)]
    pub patch: FormStatePatch,
    /// The toast to show.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notification: Option<Notification>,
    /// The page to go to, which the form leaves as an unsaved form is left.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub redirect: Option<String>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::tests::round_trip;

    #[test]
    fn a_patch_carries_only_what_changed() {
        assert_eq!(round_trip(FormStatePatch::default()), json!({}));
        let patch = FormStatePatch {
            state: Map::from_iter([("capacity".to_owned(), json!(120))]),
            fields: BTreeMap::from([(
                "reserved_seats".to_owned(),
                FieldPatch {
                    hidden: Some(false),
                    ..FieldPatch::default()
                },
            )]),
        };
        assert_eq!(
            round_trip(patch),
            json!({ "state": { "capacity": 120 }, "fields": { "reserved_seats": { "hidden": false } } })
        );
    }

    #[test]
    fn a_form_actions_result_is_its_patch_with_its_toast() {
        let result = FormActionResult {
            patch: FormStatePatch {
                state: Map::from_iter([("api_token".to_owned(), json!("tok_new"))]),
                ..FormStatePatch::default()
            },
            ..FormActionResult::default()
        };
        assert_eq!(round_trip(result), json!({ "state": { "api_token": "tok_new" } }));
    }
}
