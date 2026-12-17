// The ID is encrypted and names the panel, the tenant, the user and the credential, so that no other caller reaches the
// task.

use laravel::queue::{self, Batch, BatchId};
use rmcp::ErrorData;
use rmcp::model::{CreateTaskResult, DetailedTask, GetTaskResult, Task, TaskPayload, TaskStatus};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::server::Caller;
use crate::PanelUser;
use crate::action::queued;
use crate::ai::tools::Answer;
use crate::panel::AnyPanel;
use crate::schema::RunState;

const TTL_MS: u64 = 24 * 60 * 60 * 1000;

const POLL_INTERVAL_MS: u64 = 5_000;

#[derive(Serialize, Deserialize)]
struct Handle {
    panel: String,
    tenant: Option<String>,
    user: Value,
    credential: String,
    batch: BatchId,
    action: String,
}

pub(crate) fn started<U: PanelUser>(
    panel: &AnyPanel<U>,
    caller: &Caller<U>,
    batch: BatchId,
    action: &str,
) -> laravel::Result<CreateTaskResult> {
    let handle = Handle {
        panel: panel.path.to_string(),
        tenant: crate::tenancy::current_key(),
        user: serde_json::to_value(caller.ai.user.auth_id())?,
        credential: caller.ai.credential_key(),
        batch,
        action: action.to_owned(),
    };
    let id = laravel::crypt::encrypt(&handle)?;
    let now = timestamp(laravel::now().timestamp());
    let task = Task::new(id, TaskStatus::Working, now.clone(), now)
        .with_ttl_ms(TTL_MS)
        .with_poll_interval_ms(POLL_INTERVAL_MS);
    Ok(CreateTaskResult::new(task))
}

// A run that ended reports each record's outcome, as the HTTP API's run does, from what its finish kept for them.
pub(crate) async fn get<U: PanelUser>(
    panel: &AnyPanel<U>,
    caller: &Caller<U>,
    id: &str,
) -> Result<GetTaskResult, ErrorData> {
    let (handle, batch) = find(panel, caller, id).await?;
    let run = queued::find_run(&caller.ai.user, &handle.batch.to_string())
        .await
        .map_err(internal)?
        .ok_or_else(not_found)?;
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
    let detailed = match run.status {
        RunState::Cancelled => DetailedTask::new(task(TaskStatus::Cancelled), TaskPayload::Cancelled),
        RunState::Finished => {
            let result = Answer {
                about: format!("the end of the queued run of {}", handle.action),
                value: json!({
                    "action": handle.action,
                    "records": run.records.unwrap_or_default(),
                    "jobs": counts(&batch),
                }),
            }
            .into_result();
            let result = match serde_json::to_value(result) {
                Ok(Value::Object(result)) => result,
                _ => return Err(ErrorData::internal_error("The task's result failed.", None)),
            };
            DetailedTask::new(task(TaskStatus::Completed), TaskPayload::Completed { result })
        }
        RunState::Queued => {
            let message = format!("{}% of the jobs ran.", run.progress);
            DetailedTask::new(
                task(TaskStatus::Working).with_status_message(message),
                TaskPayload::Working,
            )
        }
    };
    Ok(GetTaskResult::new(detailed))
}

pub(crate) async fn cancel<U: PanelUser>(panel: &AnyPanel<U>, caller: &Caller<U>, id: &str) -> Result<(), ErrorData> {
    let (handle, _) = find(panel, caller, id).await?;
    queue::cancel_batch(handle.batch).await.map_err(internal)
}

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

fn counts(batch: &Batch) -> Value {
    json!({
        "total": batch.total_jobs(),
        "processed": batch.processed_jobs(),
        "failed": batch.failed_jobs(),
        "progress": batch.progress(),
    })
}

fn timestamp(instant: laravel::time::Timestamp) -> String {
    format!("{instant:.0}")
}

fn not_found() -> ErrorData {
    ErrorData::invalid_params("Task not found.", None)
}

fn internal(error: laravel::Error) -> ErrorData {
    let message = laravel::errors::public_message(&error);
    laravel::report(error);
    ErrorData::internal_error(message, None)
}
