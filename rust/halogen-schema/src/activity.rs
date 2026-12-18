use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{Component, PanelUser};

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

/// A field that an entry changed, as the viewer may see it now, or what an action reported that it changed beyond
/// the record's columns.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ActivityChange {
    /// The field's name, or the name of what an action reported.
    pub field: String,
    /// The field's label, or the one that the action gave what it reported.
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
    /// The event: `created`, `updated` or `deleted`, an action's wire name, `page_saved`, or a security
    /// event's, such as `logged_in`.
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
}

/// A page of a record's timeline, newest first: an infinite scroll prop, whose cursors travel apart
/// from it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActivityPage {
    /// The page's entries, newest first.
    pub data: Vec<ActivityEntry>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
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
}
