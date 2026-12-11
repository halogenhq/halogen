---
title: Run workers, scheduling and pruning
description: Operate queued panel work and maintain temporary files, receipts and durable workflows.
type: how-to
related:
  - deployment/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Run the processes that finish panel writes and remove expired working data. Deploy the [application](deployment.md) before configuring workers and maintenance.

## Run a queue worker

Use a worker-backed queue and supervise `queue:work`. Restart workers for every release. A synchronous queue runs work during requests and is reported by the doctor outside development. Exports plan their matching keys on workers before dispatching chunks.

```shell
./halogen-shop queue:work
```

| Panel work | What the worker runs |
|---|---|
| Account mail | Password-reset and verification emails, email-change messages and email authentication codes. |
| [Queued actions](../actions/queued-actions.md) | Jobs of 100 records, then a database notification that sums up the run. |
| [Queued and Excel exports](../resources/exports.md) | A job that plans the export by freezing the keys of its records, then a queue batch with a job for each range of 10,000 records, then the file's assembly and its notification. |
| [Imports](../resources/imports.md) | Durable workflows that coordinate batches of row-processing jobs. |
| Broadcasting | The delivery of events after committed writes. |
| [Discussions](../realtime/discussions.md) | Queued discussion notifications. |

## Check access when jobs run

Jobs restore originating panel and tenant context. Actions, exports and imports recheck panel access and membership; queued actions also reauthorize individual records. Frozen export keys keep records from moving between file ranges during concurrent writes.

Workbook assembly uses `TMPDIR` or `/tmp` before storing the result. Size worker temporary storage for the largest workbook you permit.

## Give imports their tables

Migrate workflow storage and `imported_rows` before enabling imports. Each row and its receipt commit together, so retry skips completed rows. Workflows are named `halogen.import.{Resource}`.

Retry resumes at the failed step and keeps input and receipts. Cancellation prevents later chunks; a running chunk may finish.

```rust,standalone_crate {title="database/migrations/2026_12_10_019001_create_workflow_tables.rs"}
laravel::workflow::tables!();
# fn main() {}
```

```rust,standalone_crate {title="database/migrations/2026_12_10_019002_create_imported_rows_table.rs"}
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("imported_rows", |table| {
            table.string("import_id").length(26);
            table.big_integer("line");

            table.primary(["import_id", "line"]);
        })
        .await
}
# fn main() {}
```

```shell
./halogen-shop workflow:list --name=halogen.import.ProductResource
./halogen-shop workflow:cancel 01K7XRWX0E4CMFRGZ8F5T0XFJN
./halogen-shop workflow:retry 01K7XRWX0E4CMFRGZ8F5T0XFJN
```

## Scheduled pruning [#schedule-halogenprune]

Run `schedule:run` every minute. Schedule panel pruning hourly, workflow recovery every five minutes and workflow pruning daily. With several scheduler processes, use `on_one_runner()` and shared cache.

Pruning reports removed files and records. Listing or deletion errors are reported, cleanup continues and the command exits `1`; later runs retry remaining data. Cleanup failures do not fail a user request.

```rust,standalone_crate {title="src/console/mod.rs"}
use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("halogen:prune").hourly();
    schedule.command("workflow:recover").every_five_minutes();
    schedule.command("workflow:prune").daily();
}
# fn main() {}
```

| Data | Removal rule |
|---|---|
| Unclaimed uploads | Older than one day. |
| Export and import files, abandoned work files included | Older than [`exports_retention`](files.md#keep-export-files-for-as-long-as-you-need), seven days by default. Old imports' row receipts go with them. |
| [Activity log entries](../resources/activity-log.md) | Older than `activity_log_retention`, when it is set; otherwise they stay. |
| Discussion messages | Their record has been deleted. |
| [Collaborative drafts](../realtime/collaborative-editing.md) | Idle beyond `collaboration_draft_retention`, 30 days by default. |
| [Personal access tokens](../integrations/access.md) | Expired or revoked more than one day ago. |
| OAuth codes and tokens | Expired or revoked more than one day ago, when the OAuth store is configured. |

## See also

- Reference: [Production checklist](checklist.md)
- Testing: [Test events and collaboration](../testing/events-and-notifications.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
