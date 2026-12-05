use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[cfg(test)]
use ts_rs::TS;

use crate::Notification;

/// The flash data a page receives after a redirect, by key.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Flash {
    /// The toast to show, such as "Saved.".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toast: Option<Notification>,
    /// The save that another save overtook, which the form merges.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conflict: Option<Conflict>,
    /// The URL that an action's run opens in a new tab, while the page stays.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open_url: Option<String>,
}

/// A save that another user's save overtook: nothing was written, and the form merges the record's
/// current values, field by field.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct Conflict {
    /// The record's current values of the fields the form shows, by column.
    pub theirs: Map<String, Value>,
    /// The record's current version, which the next save sends back.
    #[cfg_attr(test, ts(type = "number | string"))]
    pub version: Value,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::Status;
    use crate::tests::round_trip;

    #[test]
    fn a_toast_leaves_out_an_empty_body() {
        let toast = round_trip(Flash {
            toast: Some(Notification {
                title: "Saved.".into(),
                body: None,
                status: Status::Success,
                icon: None,
                icon_color: None,
                duration: None,
                actions: Vec::new(),
            }),
            ..Flash::default()
        });
        assert_eq!(toast, json!({ "toast": { "title": "Saved.", "status": "success" } }));
    }

    #[test]
    fn a_conflict_carries_their_values_and_the_version() {
        let mut theirs = Map::new();
        theirs.insert("title".into(), json!("Theirs"));
        let flash = round_trip(Flash {
            toast: None,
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
