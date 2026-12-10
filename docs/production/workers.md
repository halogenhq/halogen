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

Run workers and the scheduled maintenance, so that the panel's queued work finishes and temporary files don't pile up.

Before you start: deploy the application as [Deploy a panel](deployment.md) describes. The framework's [queues guide](https://laravel.com/rust/docs/0.x/queues.md) and [scheduling guide](https://laravel.com/rust/docs/0.x/scheduling.md) cover how to run and configure the processes.

## Run a queue worker

```shell
./halogen-shop queue:work
```

Choose a connection that workers read, such as `QUEUE_CONNECTION=database`, and keep at least one worker running under your process manager. Restart the workers with each release so that they load its code.

| Panel work | What the worker runs |
|---|---|
| Account mail | Password-reset and verification emails, email-change messages and email authentication codes. |
| [Queued actions](../actions/queued-actions.md) | Jobs of 100 records, then a database notification that sums up the run. |
| [Queued and Excel exports](../resources/exports.md) | A job that plans the export by freezing the keys of its records, then a queue batch with a job for each range of 10,000 records, then the file's assembly and its notification. |
| [Imports](../resources/imports.md) | Durable workflows that coordinate batches of row-processing jobs. |
| Broadcasting | The delivery of events after committed writes. |
| [Discussions](../realtime-and-collaboration/discussions.md) | Queued discussion notifications. |

Your application's own queued notifications need workers too. On a `sync` default connection, queued work runs inside the request, and the doctor reports that setting outside `local` and `testing`.

## Check access when jobs run

Each job enters the panel and the tenant of the request that queued it. Queued actions, exports and imports check that their user may still enter the panel and still belongs to the tenant before they go on, and a queued action also authorizes each record and skips the ones the user can't act on.

An export's plan runs on a worker rather than in the request, since it reads the key of every record that the list holds. It freezes those keys, in the list's order, in ranges on the files disk, so that writes made while the jobs run move no record from one part of the file to another. Excel assembly works in the system's temporary directory, `TMPDIR` or `/tmp`, before it stores the workbook on the files disk; give workers enough temporary space for the largest workbook you allow.

## Give imports their tables

Create the workflow tables and the table of imported rows:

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

An imported row's write and its receipt share a transaction. A retried chunk skips the rows that have a receipt, so a run never writes a row twice after a worker fails.

Each resource's workflow is named `halogen.import.{Resource}`. Inspect or control a run through the framework's commands:

```shell
./halogen-shop workflow:list --name=halogen.import.ProductResource
./halogen-shop workflow:cancel 01K7XRWX0E4CMFRGZ8F5T0XFJN
./halogen-shop workflow:retry 01K7XRWX0E4CMFRGZ8F5T0XFJN
```

A failed run keeps its input and its receipts, and a retry resumes it at the step that failed. Cancelling stops the steps after it and is checked before each chunk; a chunk that is already running may finish.

## Schedule `halogen:prune`

Call `schedule:run` every minute and register the maintenance tasks:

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

`workflow:recover` queues again the runs whose wake-ups were lost, and `workflow:prune` removes the records of finished workflows. On Laravel Cloud, turn on the environment's scheduler. When several servers run the scheduler, add `.on_one_runner()` to each task and configure a shared cache.

`halogen:prune` visits every panel and removes:

| Data | Removal rule |
|---|---|
| Unclaimed uploads | Older than one day. |
| Export and import files, abandoned work files included | Older than [`exports_retention`](files.md#keep-export-files-for-as-long-as-you-need), seven days by default. Old imports' row receipts go with them. |
| [Activity log entries](../realtime-and-collaboration/activity-log.md) | Older than `activity_log_retention`, when it is set; otherwise they stay. |
| Discussion messages | Their record has been deleted. |
| [Collaborative drafts](../realtime-and-collaboration/collaborative-editing.md) | Idle beyond `collaboration_draft_retention`, 30 days by default. |
| [Personal access tokens](../ai-and-apis/access.md) | Expired or revoked more than one day ago. |
| OAuth codes and tokens | Expired or revoked more than one day ago, when the OAuth store is configured. |

The command prints how many files it removed and how many records of each store that is turned on. A failure to list or delete goes to error reporting: the rest of the cleanup goes on, the command exits with `1`, and the next scheduled run tries the remaining data again. A failed cleanup never fails a user's request.

The [assistant guide](../ai-and-apis/assistant.md) describes how long conversations are kept.

## See also

- How-to: [Store uploads and files](files.md)
- Testing: [Test exports and imports](../testing/exports-and-imports.md)
- Reference: [Console commands](../reference/commands.md)
