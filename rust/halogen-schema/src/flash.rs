use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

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
    /// The URL that an action's run opens in a new tab, while the page stays.
    pub open_url: Option<String>,
    /// The option of the related record that a select's option form created or edited, which the
    /// select chooses or relabels.
    pub option: Option<crate::SelectOption>,
    /// The recovery codes that setting app authentication up, or replacing the codes, just made,
    /// which the page shows this once.
    pub recovery_codes: Option<Vec<String>>,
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
    /// The current version, which the next save sends back.
    pub version: Value,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::Status;
    use crate::tests::round_trip;

    fn toast(title: &str) -> Notification {
        Notification {
            title: title.into(),
            body: None,
            body_html: None,
            status: Status::Success,
            color: None,
            icon: None,
            icon_color: None,
            duration: None,
            actions: Vec::new(),
            icon_nodes: IconNodes::new(),
            request_id: None,
        }
    }

    #[test]
    fn the_toasts_keep_their_order_and_leave_out_an_empty_body() {
        let toasts = round_trip(Flash {
            toasts: vec![toast("Created"), toast("Confirmation email sent")],
            ..Flash::default()
        });
        assert_eq!(
            toasts,
            json!({ "toasts": [
                { "title": "Created", "status": "success" },
                { "title": "Confirmation email sent", "status": "success" },
            ] })
        );
    }

    #[test]
    fn a_conflict_carries_their_values_and_the_version() {
        let mut theirs = Map::new();
        theirs.insert("title".into(), json!("Theirs"));
        let flash = round_trip(Flash {
            conflict: Some(Conflict {
                theirs,
                version: json!(4),
            }),
            ..Flash::default()
        });
        assert_eq!(
            flash,
            json!({ "conflict": { "theirs": { "title": "Theirs" }, "version": 4 } })
        );
    }

    #[test]
    fn a_url_to_open_in_a_new_tab_is_camel_cased() {
        let flash = round_trip(Flash {
            open_url: Some("https://pay.example.com/invoices/1".into()),
            ..Flash::default()
        });
        assert_eq!(flash, json!({ "openUrl": "https://pay.example.com/invoices/1" }));
    }
}
