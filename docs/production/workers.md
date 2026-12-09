---
title: Run queue workers, the scheduler and pruning
description: Run background jobs, schedule file and record pruning, and recover durable imports after worker failures.
type: how-to
related:
  - production/deployment
  - actions/queued-actions
  - resources/imports
  - resources/exports
  - production/files
prerequisites:
  - core-concepts/writes
---

Run workers and scheduled maintenance so queued panel work completes and temporary files don't accumulate.

Before you start: deploy the application as described in [Deploy a panel](deployment.md). The framework's [queues guide](https://laravel.com/rust/docs/0.x/queues.md) and [scheduling guide](https://laravel.com/rust/docs/0.x/scheduling.md) cover process configuration.

## Run a queue worker

```shell
./halogen-shop queue:work
```

Select a worker-backed connection, such as `QUEUE_CONNECTION=database`, and keep at least one worker running under your process manager. Restart workers with each release to load its code.

| Panel work | What the worker runs |
|---|---|
| Account mail | Password-reset and verification emails, email-change messages and email authentication codes. |
| [Queued actions](../actions/queued-actions.md) | Jobs of 100 records, followed by a database notification summarizing the run. |
| [Queued and Excel exports](../resources/exports.md) | A queue batch with a job for each range of 10,000 records, then file assembly and notification. |
| [Imports](../resources/imports.md) | Durable workflows coordinating batches of row-processing jobs. |
| Broadcasting | Delivery of events after committed writes. |
| [Discussions](../realtime-and-collaboration/discussions.md) | Queued discussion notifications. |

Your application's own queued notifications need workers too. With a `sync` default connection, queued work executes inside the request. The doctor reports that setting outside `local` and `testing`.

## Check access when jobs run

Jobs restore the originating panel and tenant. Queued actions, exports and imports check that their user can still enter the panel and access the tenant before proceeding. A queued action also authorizes each record and skips records the user can't act on.

Exports freeze their selected keys into ranges on the files disk so concurrent writes don't move records between export parts. Excel assembly uses the system temporary directory, `TMPDIR` or `/tmp`, before storing the workbook on the files disk. Give workers enough temporary space for the largest allowed workbook.

## Give imports their tables

Create the workflow tables and the row-receipt table:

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

An imported row's write and its receipt share a transaction. A retried chunk skips rows with receipts, which prevents the same run from writing a row twice after a worker failure.

Each resource's workflow is named `halogen.import.{Resource}`. Inspect or control a run through the framework commands:

```shell
./halogen-shop workflow:list --name=halogen.import.ProductResource
./halogen-shop workflow:cancel 01K7XRWX0E4CMFRGZ8F5T0XFJN
./halogen-shop workflow:retry 01K7XRWX0E4CMFRGZ8F5T0XFJN
```

A failed run retains its input and receipts. Retrying resumes at the failed step. Cancellation prevents later steps and is checked before each chunk; a chunk already executing can finish.

## Schedule `halogen:prune`

Invoke `schedule:run` every minute and register the maintenance tasks:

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

`workflow:recover` requeues runs whose wake-ups were lost. `workflow:prune` removes finished workflow records. On Laravel Cloud, enable the environment's scheduler. If several servers run the scheduler, add `.on_one_runner()` to each task and configure a shared cache.

`halogen:prune` visits every panel and applies these rules:

| Data | Removal rule |
|---|---|
| Unclaimed uploads | Older than one day. |
| Export and import files, including abandoned work files | Older than [`exports_retention`](files.md#keep-export-files-for-as-long-as-you-need), seven days by default. Old imports' row receipts are removed too. |
| [Activity log entries](../realtime-and-collaboration/activity-log.md) | Older than `activity_log_retention`, when configured; otherwise retained. |
| Discussion messages | Their record has been deleted. |
| [Collaborative drafts](../realtime-and-collaboration/collaborative-editing.md) | Idle beyond `collaboration_draft_retention`, 30 days by default. |
| [Personal access tokens](../ai-and-apis/access.md) | Expired or revoked more than one day ago. |
| OAuth codes and tokens | Expired or revoked more than one day ago, when the OAuth store is configured. |

The command prints file counts and counts for the enabled record stores. Listing or deletion failures go to error reporting. Other cleanup continues, but the command exits with `1`; the next scheduled run retries the remaining data. Cleanup failures don't fail a user's request.

Conversation retention is described in the [assistant guide](../ai-and-apis/assistant.md).

## See also

- How-to: [Store uploads and files](files.md)
- Testing: [Test exports and imports](../testing/exports-and-imports.md)
- Reference: [Console commands](../reference/commands.md)
