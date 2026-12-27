use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::props::OptionLabels;
use crate::{Component, IconNodes, PanelUser};

/// What an entry of the activity log records.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ActivityKind {
    /// A record was created.
    #[default]
    Created,
    /// A record was updated, or the form of a page was saved.
    Updated,
    /// A record was deleted.
    Deleted,
    /// An action ran, on a record, or on none from a resource, a page or the panel.
    Action,
    /// A bulk action ran on a record, among the others of its run, which share its batch.
    BulkAction,
    /// A user logged in or out, reset their password, was denied a request, or exported or imported
    /// records: an entry with an actor and no record.
    Security,
}

/// What acted as the actor of an entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ActivityOriginKind {
    /// An AI client, through the panel's MCP server.
    Mcp,
    /// A client of the panel's HTTP API.
    Api,
    /// The panel's assistant.
    Assistant,
}

/// Where an entry comes from, when it isn't the panel's own pages.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ActivityOrigin {
    /// What the client is.
    pub kind: ActivityOriginKind,
    /// The client's name, such as `Claude`, for an MCP or an API client.
    pub client: Option<String>,
    /// The ID of the conversation in which the user approved the write, for the assistant.
    pub conversation: Option<String>,
}

/// A field that an entry changed, as the viewer may see it now, what a relation manager attached and detached, or what
/// an action reported that it changed beyond the record's columns.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ActivityChange {
    /// The field's name, the relation manager's prop, as `relationManager:tags`, whose values are the keys that it
    /// attached in `new` and those that it detached in `old`, or the name of what an action reported.
    pub field: String,
    /// The field's label, the relation manager's title, or the label that the action gave what it reported.
    pub label: String,
    /// The value before the write, `null` for a create.
    pub old: Value,
    /// The value after the write, `null` for a delete.
    pub new: Value,
    /// Whether the value is secret: the activity log shows that it changed alone, and a proposal the
    /// value that it writes, with `old` null.
    #[serde(default, skip_serializing_if = "crate::components::is_false")]
    pub masked: bool,
    /// The form's field, which formats both values as the record's View page would.
    pub component: Option<Component>,
    /// What the items of a list of related records hold their record's key under, by the list's path, as
    /// `slots.cues`. Two items with one key are the same item before and after the write. A related record that
    /// the write left as it was may hold its key alone. A list that a column holds has no entry here.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub item_keys: BTreeMap<String, String>,
    /// The titles of the records that either value names, by the field or by the path of a select in a list's
    /// items. A record whose title the viewer may not see has none, so its key shows.
    #[serde(default, skip_serializing_if = "OptionLabels::is_empty")]
    pub option_labels: OptionLabels,
    /// Whether Restore puts the field's old value back for the viewer: the resource is `restorable`, the viewer
    /// may write the field, and the log kept its old value, which it keeps of no secret, relationship or file.
    #[serde(default, skip_serializing_if = "crate::components::is_false")]
    pub restorable: bool,
}

/// An entry of the activity log, as a viewer sees it.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ActivityEntry {
    /// The entry's ID, a ULID.
    pub id: String,
    /// What the entry records.
    pub kind: ActivityKind,
    /// The event: `created`, `updated` or `deleted`, `values_restored` for a restore, `reorder` for a
    /// reordering, an action's wire name, `page_saved`, or a security event's, such as `logged_in`.
    pub event: String,
    /// What happened, in the panel's words: "Created", or an action's label.
    pub label: String,
    /// The user who wrote, ran or did it, when the account still exists.
    pub actor: Option<PanelUser>,
    /// Where the entry comes from, when it isn't the panel's own pages: a client that acted as the
    /// actor.
    pub origin: Option<ActivityOrigin>,
    /// The slug of the resource or of the page that the entry happened on, when it has one: a record's
    /// resource, a saved page, or the resource or page whose action ran on no record.
    pub resource: Option<String>,
    /// What one record of the resource is called, such as "post", or the title of the page.
    pub resource_label: Option<String>,
    /// The record's key, when the entry has a record.
    pub record_key: Option<String>,
    /// The record's View page, when the record still exists and the viewer may view it.
    pub record_url: Option<String>,
    /// How many records the bulk run of the entry wrote, which share its batch.
    pub batch_size: Option<u64>,
    /// The fields that the write changed and the viewer may see now, in the form's order, then what an action
    /// reported that it changed beyond them.
    #[serde(default)]
    pub changes: Vec<ActivityChange>,
    /// When it happened, in RFC 3339.
    pub created_at: String,
    /// Where Restore previews the entry's restorable changes, `GET` with `field` for one of them, and puts their
    /// old values back, `POST` with an [`ActivityRestoreWrite`]: present when the viewer may restore one of them.
    pub restore_url: Option<String>,
    /// The entry whose old values this one put back, while the log keeps it.
    pub restored_from: Option<ActivityRestoredFrom>,
}

/// The entry whose old values a restore put back.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ActivityRestoredFrom {
    /// The entry's ID, a ULID.
    pub id: String,
    /// When it happened, in RFC 3339.
    pub created_at: String,
}

/// What Restore would write on the record as it stands, which `GET {restoreUrl}` answers as a write's preview
/// tells it: each field whose value it changes, with its value now as `old` and the value it puts back as `new`,
/// and the record's version, which the restore sends back.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActivityRestorePreview {
    /// The fields that the restore changes, in the form's order: none when the record holds their old values
    /// already.
    pub changes: Vec<ActivityChange>,
    /// The drawings of the icons that the changes' fields name.
    #[serde(rename = "iconNodes", default, skip_serializing_if = "IconNodes::is_empty")]
    pub icon_nodes: IconNodes,
    /// The record's version as the preview read it: none for a resource that checks no versions.
    pub version: Option<Value>,
}

/// The JSON body of a restore, `POST {restoreUrl}`: the fields whose old values it puts back, and the version
/// that its preview read.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActivityRestoreWrite {
    /// The fields, as the entry's changes name them, such as `title` or a locale's `summary.vi`.
    pub fields: Vec<String>,
    /// The version that the preview gave, which a save since refuses.
    pub version: Option<Value>,
}

/// A page of a record's timeline, newest first: an infinite scroll prop, whose cursors travel apart
/// from it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActivityPage {
    /// The page's entries, newest first.
    pub data: Vec<ActivityEntry>,
    /// The drawings of the icons that the changes' fields name.
    #[serde(rename = "iconNodes", default, skip_serializing_if = "IconNodes::is_empty")]
    pub icon_nodes: IconNodes,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::SelectOption;
    use crate::props::OptionLabel;
    use crate::tests::round_trip;

    #[test]
    fn an_entry_round_trips_without_what_it_lacks() {
        let entry = round_trip(ActivityEntry {
            id: "01K7XRWX0E4CMFRGZ8F5T0XFJN".into(),
            kind: ActivityKind::Updated,
            event: "updated".into(),
            label: "Updated".into(),
            changes: vec![ActivityChange {
                field: "title".into(),
                label: "Title".into(),
                old: json!("Draft"),
                new: json!("Final"),
                ..ActivityChange::default()
            }],
            created_at: "2026-12-08T10:00:00Z".into(),
            ..ActivityEntry::default()
        });
        assert_eq!(
            entry,
            json!({
                "id": "01K7XRWX0E4CMFRGZ8F5T0XFJN",
                "kind": "updated",
                "event": "updated",
                "label": "Updated",
                "changes": [{ "field": "title", "label": "Title", "old": "Draft", "new": "Final" }],
                "createdAt": "2026-12-08T10:00:00Z",
            })
        );
    }

    #[test]
    fn a_bulk_entry_carries_its_batch_size_and_a_masked_change() {
        let entry = round_trip(ActivityEntry {
            kind: ActivityKind::BulkAction,
            batch_size: Some(20),
            changes: vec![ActivityChange {
                field: "password".into(),
                label: "Password".into(),
                masked: true,
                ..ActivityChange::default()
            }],
            ..ActivityEntry::default()
        });
        assert_eq!(entry["kind"], "bulkAction");
        assert_eq!(entry["batchSize"], 20);
        assert_eq!(entry["changes"][0]["masked"], true);
    }

    #[test]
    fn an_entry_names_the_client_that_acted_as_its_actor() {
        let entry = round_trip(ActivityEntry {
            origin: Some(ActivityOrigin {
                kind: ActivityOriginKind::Mcp,
                client: Some("Claude".into()),
                conversation: None,
            }),
            ..ActivityEntry::default()
        });
        assert_eq!(entry["origin"], json!({ "kind": "mcp", "client": "Claude" }));
        let assistant = round_trip(ActivityEntry {
            origin: Some(ActivityOrigin {
                kind: ActivityOriginKind::Assistant,
                client: None,
                conversation: Some("01K7XRWX0E4CMFRGZ8F5T0XFJN".into()),
            }),
            ..ActivityEntry::default()
        });
        assert_eq!(
            assistant["origin"],
            json!({ "kind": "assistant", "conversation": "01K7XRWX0E4CMFRGZ8F5T0XFJN" })
        );
    }

    #[test]
    fn a_change_of_a_list_names_its_items_keys_and_the_records_that_they_choose() {
        let change = round_trip(ActivityChange {
            field: "slots".into(),
            old: json!([{ "id": 1 }, { "id": 2, "band_id": 4 }]),
            new: json!([{ "id": 1 }, { "id": 2, "band_id": 5 }]),
            item_keys: [("slots".to_owned(), "id".to_owned())].into(),
            option_labels: OptionLabels(
                [(
                    "slots.band_id".to_owned(),
                    OptionLabel::Options(vec![SelectOption::new("5", "The Cures")]),
                )]
                .into(),
            ),
            ..ActivityChange::default()
        });
        assert_eq!(change["itemKeys"], json!({ "slots": "id" }));
        assert_eq!(
            change["optionLabels"],
            json!({ "slots.band_id": [{ "value": "5", "label": "The Cures" }] })
        );
    }

    #[test]
    fn a_restore_names_the_entry_it_restored_from_and_its_restorable_changes() {
        let entry = round_trip(ActivityEntry {
            event: "values_restored".into(),
            restore_url: Some("/admin/posts/5/activity/01K7XRWX0E4CMFRGZ8F5T0XFJP/restore".into()),
            restored_from: Some(ActivityRestoredFrom {
                id: "01K7XRWX0E4CMFRGZ8F5T0XFJN".into(),
                created_at: "2026-12-08T10:00:00Z".into(),
            }),
            changes: vec![ActivityChange {
                field: "title".into(),
                restorable: true,
                ..ActivityChange::default()
            }],
            ..ActivityEntry::default()
        });
        assert_eq!(entry["restoredFrom"]["createdAt"], "2026-12-08T10:00:00Z");
        assert_eq!(
            entry["restoreUrl"],
            "/admin/posts/5/activity/01K7XRWX0E4CMFRGZ8F5T0XFJP/restore"
        );
        assert_eq!(entry["changes"][0]["restorable"], true);
        let preview = round_trip(ActivityRestorePreview::default());
        assert_eq!(preview, json!({ "changes": [] }));
    }
}
