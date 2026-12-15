//! Queued actions as MCP tasks, for a client that declares the `io.modelcontextprotocol/tasks`
//! extension on its call: `run-action` on a queued action answers a task once its batch is queued,
//! `tasks/get` reports the batch's progress from `find_batch`, and `tasks/cancel` cancels it with
//! `cancel_batch`. The task's ID is a handle encrypted with the application's key, which names the
//! batch and binds it to the panel, the tenant, the user and the credential, so that no other
//! caller reaches it. A batch's records' own outcomes are the user's notification's, in the panel.

use laravel::queue::{self, Batch, BatchId};
use rmcp::ErrorData;
use rmcp::model::{CreateTaskResult, DetailedTask, GetTaskResult, Task, TaskPayload, TaskStatus};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::server::Caller;
use super::tools::Answer;
use crate::http::PanelUser;
use crate::panel::AnyPanel;

/// How long a client may poll a task, in milliseconds: a day, as long as the panel follows a run.
const TTL_MS: u64 = 24 * 60 * 60 * 1000;

/// How long a client waits between two polls, in milliseconds.
const POLL_INTERVAL_MS: u64 = 5_000;

/// What a task's ID holds, encrypted.
#[derive(Serialize, Deserialize)]
struct Handle {
    panel: String,
    tenant: Option<String>,
    user: Value,
    credential: String,
    batch: BatchId,
    action: String,
    records: usize,
}

/// The task of the queued run of the action labelled `action` on `records` records, whose batch is
/// `batch`, started by `caller`.
///
/// # Errors
///
/// Fails when the handle can't be encrypted.
pub(super) fn started<U: PanelUser>(
    panel: &AnyPanel<U>,
    caller: &Caller<U>,
    batch: BatchId,
    action: &str,
    records: usize,
) -> laravel::Result<CreateTaskResult> {
    let handle = Handle {
        panel: panel.path.to_string(),
        tenant: crate::tenancy::current_key(),
        user: serde_json::to_value(caller.ai.user.auth_id())?,
        credential: caller.ai.credential_key(),
        batch,
        action: action.to_owned(),
        records,
    };
    let id = laravel::crypt::encrypt(&handle)?;
    let now = timestamp(laravel::now().timestamp());
    let task = Task::new(id, TaskStatus::Working, now.clone(), now)
        .with_ttl_ms(TTL_MS)
        .with_poll_interval_ms(POLL_INTERVAL_MS);
    Ok(CreateTaskResult::new(task))
}

/// `tasks/get`: the task `id` as its batch stands, `completed` with the batch's counts once every job
/// ran, `cancelled` once the user cancelled it, and `working` with its progress until then.
///
/// # Errors
///
/// `-32602` for an ID that isn't one of `caller`'s tasks here, or whose batch is gone.
pub(super) async fn get<U: PanelUser>(
    panel: &AnyPanel<U>,
    caller: &Caller<U>,
    id: &str,
) -> Result<GetTaskResult, ErrorData> {
    let (handle, batch) = find(panel, caller, id).await?;
    let task = |status: TaskStatus| {
        Task::new(
            id,
            status,
            timestamp(batch.created_at()),
            timestamp(laravel::now().timestamp()),
        )
        .with_ttl_ms(TTL_MS)
        .with_poll_interval_ms(POLL_INTERVAL_MS)
    };
    let detailed = if batch.is_cancelled() {
        DetailedTask::new(task(TaskStatus::Cancelled), TaskPayload::Cancelled)
    } else if batch.is_finished() {
        let result = Answer {
            about: format!("the end of the queued run of {}", handle.action),
            value: json!({
                "action": handle.action,
                "records": handle.records,
                "jobs": counts(&batch),
            }),
        }
        .into_result();
        let result = match serde_json::to_value(result) {
            Ok(Value::Object(result)) => result,
            _ => return Err(ErrorData::internal_error("The task's result failed.", None)),
        };
        DetailedTask::new(task(TaskStatus::Completed), TaskPayload::Completed { result })
    } else {
        let message = format!("{}% of the jobs ran.", batch.progress());
        DetailedTask::new(
            task(TaskStatus::Working).with_status_message(message),
            TaskPayload::Working,
        )
    };
    Ok(GetTaskResult::new(detailed))
}

/// `tasks/cancel`: cancels the task `id`'s batch, whose jobs that haven't started are skipped, and
/// whose notification counts their records as not attempted.
///
/// # Errors
///
/// As [`get`].
pub(super) async fn cancel<U: PanelUser>(panel: &AnyPanel<U>, caller: &Caller<U>, id: &str) -> Result<(), ErrorData> {
    let (handle, _) = find(panel, caller, id).await?;
    queue::cancel_batch(handle.batch).await.map_err(internal)
}

/// The handle that `id` holds and its batch, when it is one of `caller`'s tasks in this panel and
/// under this tenant.
async fn find<U: PanelUser>(panel: &AnyPanel<U>, caller: &Caller<U>, id: &str) -> Result<(Handle, Batch), ErrorData> {
    let user = serde_json::to_value(caller.ai.user.auth_id()).ok();
    let handle = laravel::crypt::decrypt::<Handle>(id)
        .ok()
        .filter(|handle| {
            handle.panel == panel.path
                && handle.tenant == crate::tenancy::current_key()
                && Some(&handle.user) == user.as_ref()
                && handle.credential == caller.ai.credential_key()
        })
        .ok_or_else(not_found)?;
    let batch = queue::find_batch(handle.batch)
        .await
        .map_err(internal)?
        .ok_or_else(not_found)?;
    Ok((handle, batch))
}

/// A batch's counts of jobs, each of one chunk of its records.
fn counts(batch: &Batch) -> Value {
    json!({
        "total": batch.total_jobs(),
        "processed": batch.processed_jobs(),
        "failed": batch.failed_jobs(),
        "progress": batch.progress(),
    })
}

/// An instant as ISO 8601, to the second, in UTC.
fn timestamp(instant: laravel::time::Timestamp) -> String {
    format!("{instant:.0}")
}

fn not_found() -> ErrorData {
    ErrorData::invalid_params("Task not found.", None)
}

fn internal(error: laravel::Error) -> ErrorData {
    laravel::report(error);
    ErrorData::internal_error("The task failed.", None)
}
