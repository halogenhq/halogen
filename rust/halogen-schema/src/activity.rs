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
    /// Another user, on the panel's own pages.
    Impersonation,
}

/// Where an entry comes from, when it isn't the actor on the panel's own pages.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ActivityOrigin {
    /// What acted as the actor.
    pub kind: ActivityOriginKind,
    /// The client's name, such as `Claude`, for an MCP or an API client.
    pub client: Option<String>,
    /// The ID of the conversation in which the user approved the write, for the assistant.
    pub conversation: Option<String>,
    /// The name of the user who acted as the actor, when the account still exists, for an impersonation.
    pub impersonator: Option<String>,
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
    /// Where the entry comes from, when it isn't the actor on the panel's own pages: a client, or a user, that
    /// acted as them.
    pub origin: Option<ActivityOrigin>,
    /// The slug of the resource or of the page that the entry happened on, when it has one: a record's
    /// resource, a saved page, or the resource or page whose action ran on no record.
    pub resource: Option<String>,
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
    pub version: Option<String>,
}

/// The JSON body of a restore, `POST {restoreUrl}`: the fields whose old values it puts back. The version that its
/// preview read goes in `If-Match`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActivityRestoreWrite {
    /// The fields, as the entry's changes name them, such as `title` or a locale's `summary.vi`.
    pub fields: Vec<String>,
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
