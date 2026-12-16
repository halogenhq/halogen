use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::RecordOutcome;
use crate::props::{RecordGroup, TableSummaries};

/// A page of a resource's records from the panel's HTTP API: Laravel's paginator, beside the page's
/// groups and the summaries.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RecordPage {
    /// The paginator, with the records in its `data`.
    #[serde(flatten)]
    pub page: Map<String, Value>,
    /// The groups of the page's records, on a page that the request groups.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub groups: Option<Vec<RecordGroup>>,
    /// The summaries of the columns, when the request asks for them and the list sums any up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summaries: Option<TableSummaries>,
}

/// What an action of a resource did, or the detach of related records, as the panel's HTTP API
/// answers it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ActionRunResult {
    /// The outcome of each record that the request selected, or none for an action of the resource as
    /// a whole.
    pub records: Vec<RecordOutcome>,
    /// The data that the action answers with, or `null` without any.
    pub data: Value,
}

/// What an action of the panel did, which runs on no resource, as the panel's HTTP API answers it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PanelActionResult {
    /// The data that the action answers with, or `null` without any.
    pub data: Value,
}

/// The body of the HTTP API's `202` to an action that the queue runs.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AcceptedRun {
    /// The URL of the run, which answers its [`RunStatus`].
    pub run: String,
}

/// A queued run, which the URL of its `202` answers to the user who started it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RunStatus {
    /// The run's ID.
    pub id: String,
    /// The action's name.
    pub action: String,
    /// Where the run is.
    pub status: RunState,
    /// How much of the run is done, in percent.
    pub progress: u8,
    /// The outcome of each record, once the run ended.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub records: Option<Vec<RecordOutcome>>,
}

/// Where a queued run is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RunState {
    /// The queue hasn't finished the run.
    Queued,
    /// The run ended.
    Finished,
    /// The run was cancelled.
    Cancelled,
}
