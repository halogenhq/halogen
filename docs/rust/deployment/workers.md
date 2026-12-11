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

Run the processes that finish the panel's queued work and remove expired working data. Deploy the [application](deployment.md) before you set up workers and maintenance.

## Run a queue worker

Use a queue that workers read, and supervise `queue:work`. Restart the workers on every release. A `sync` queue runs the work inside the request, which the doctor reports outside development. An export plans its records' keys on a worker before it dispatches its jobs.

```shell
./halogen-shop queue:work
```

| Panel work | What the worker runs |
|---|---|
| Account mail | Password reset and verification emails, email change messages and email authentication codes. |
| [Queued actions](../actions/queued-actions.md) | Jobs of 100 records, then a database notification that sums the run up. |
| [Queued and Excel exports](../resources/exports.md) | A job that plans the export by freezing the keys of its records, then a queue batch with a job for each range of 10,000 records, then the file's assembly and its notification. |
| [Imports](../resources/imports.md) | A durable workflow that dispatches batches of jobs, each writing a chunk of rows, then notifies the user. |
| Broadcasting | The delivery of events after committed writes. |
| [Discussions](../realtime/discussions.md) | Queued discussion notifications. |

A relation manager's export and import run the same jobs as a resource's, over its owner's related records.

## Check access when jobs run

A job enters the panel and the tenant of the request that queued it. Actions, exports and imports check the panel's access and the tenant's membership again, and queued actions authorize each record again. A relation manager's export or import binds the manager to its owner record again, as the owner's edit page does. An export's frozen keys keep a record from moving between the file's ranges while others write.

The workbook's assembly writes to `TMPDIR`, or `/tmp`, before it stores the result. Size the workers' temporary storage for the largest workbook you allow.

## Give imports their tables

An import runs in the workflow tables and records each written row in the `imported_rows` table. `halogen:install --imports` writes both migrations, and leaves out the workflow tables when a migration already declares them with `workflow::tables!`. It also says when the job batch tables, which `laravel::queue::tables!()` declares, or the panel's database notifications are missing. Run `migrate` before you enable an import:

```shell
./halogen-shop halogen:install --imports
./halogen-shop migrate
```

The migrations it writes:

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

[`halogen:doctor`](doctor.md) reports a missing `imported_rows` table on each importing model's connection, and a missing workflow table when the default workflow store keeps its runs in the database.

Each row commits with its receipt, so a job that runs again skips the rows it wrote. A resource's workflow is named `halogen.import.{Resource}`, and a relation manager's `halogen.import.{Manager}`. The user follows an import among their queued runs and can cancel it there. A retry resumes at the failed step and keeps the input and the receipts. A cancelled run dispatches no more chunks, and a chunk that is running may finish.

```shell
./halogen-shop workflow:list --name=halogen.import.ProductResource
./halogen-shop workflow:cancel 01K7XRWX0E4CMFRGZ8F5T0XFJN
./halogen-shop workflow:retry 01K7XRWX0E4CMFRGZ8F5T0XFJN
```

## Scheduled pruning [#schedule-halogenprune]

Run `schedule:run` every minute. Schedule the panel's pruning hourly, the workflows' recovery every five minutes and their pruning daily. With several scheduler processes, use `on_one_runner()` and a shared cache.

Pruning reports the files and records it removed. An error while listing or deleting is reported, the cleanup goes on and the command exits `1`; the next run retries what is left. A failed cleanup never fails a user's request.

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
| Discussion messages | Their record was deleted. |
| [Collaborative drafts](../realtime/collaborative-editing.md) | Idle beyond `collaboration_draft_retention`, 30 days by default. |
| [Personal access tokens](../integrations/access.md) | Expired or revoked more than one day ago. |
| OAuth codes and tokens | Expired or revoked more than one day ago, when the OAuth store is set up. |

## See also

- Reference: [Production checklist](checklist.md)
- How-to: [Check a release with halogen:doctor](doctor.md)
- Testing: [Test events and collaboration](../testing/events-and-notifications.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
