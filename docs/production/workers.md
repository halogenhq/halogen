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

Keep a panel's background work running in production: a queue worker for what runs after the request, and the scheduler that prunes the files and records the panel leaves behind.

Before you start: the server runs as [Deploy a panel](deployment.md) describes. The framework's [queues guide](https://laravel.com/rust/docs/0.x/queues.md) and [scheduling guide](https://laravel.com/rust/docs/0.x/scheduling.md) cover workers and the scheduler of any application.

## Run a queue worker

```shell
./halogen-shop queue:work
```

Run at least one worker under your process manager, beside the server, with a queue connection that isn't `sync`, such as `QUEUE_CONNECTION=database`. A panel needs one when it uses any of these:

- `password_reset()`, `email_verification()` and the codes of email authentication, which queue their emails;
- an action marked [`queued()`](../actions/queued-actions.md), which runs in jobs of 100 records and sums up its run in a database notification;
- a [queued export](../resources/exports.md) or an Excel export, which runs as a queue batch of a job for every 10,000 records;
- an [import](../resources/imports.md), which runs on a durable workflow of queue batches;
- a panel built with `broadcasting()`, whose broadcasts the framework delivers through the queue;
- the notifications of [discussions](../realtime-and-collaboration/discussions.md);
- notifications your own code queues.

On a `sync` default queue that work runs inside the request instead, holding the user's page until it ends, and `halogen:doctor` reports such a queue outside `local` and `testing`. A worker runs the code it was compiled with, so restart every worker with the server on each deploy.

## What a job checks before it runs

Each job carries the panel and the tenant of the request that queued it, and runs under them. Before it reads or writes anything, a job of a queued action, an export or an import checks again that the panel lets its user in and, in a panel with tenants, that they still belong to the tenant. A job whose user lost either while it waited is refused before it starts its work. A queued action's job also authorizes each record again, and skips the records the user has lost the right to run it on.

An export freezes the keys of its records as it starts, in files of 10,000 keys on the panel's files disk, so each job writes its part of the file from records that no later write moves between parts. An Excel workbook is then written through the system's temporary directory, `TMPDIR` or `/tmp`, before it goes to the files disk, so a worker needs room there for the largest workbook its users export.

## Give imports their tables

An import keeps its run in the framework's workflow tables, and records each row it writes in an `imported_rows` table, so a run that a stopped worker left goes on without writing a row twice. A panel with an import needs both migrations:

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

Each resource's imports run as the workflow `halogen.import.{Resource}`. The framework's workflow commands manage them:

```shell
./halogen-shop workflow:list --name=halogen.import.ProductResource
./halogen-shop workflow:cancel 01K7XRWX0E4CMFRGZ8F5T0XFJN
./halogen-shop workflow:retry 01K7XRWX0E4CMFRGZ8F5T0XFJN
```

A run that failed keeps its file and the record of the rows it wrote, so `workflow:retry` resumes it from the step that failed without writing a row twice. `workflow:cancel` prevents further workflow steps. Import jobs check cancellation before each chunk; a chunk already running can finish.

## Schedule `halogen:prune`

Run the scheduler every minute, as the framework's deployment guide shows, and schedule `halogen:prune` with the workflows' own commands:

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

`workflow:recover` requeues a run whose wake-up a stopped worker lost, and `workflow:prune` deletes the finished runs. Each run of `halogen:prune` cleans every panel of the application, and deletes:

- the uploads that no save took within a day;
- the files of exports and imports older than the panel's [`exports_retention`](files.md#keep-export-files-for-as-long-as-you-need), a week unless set, with the record of the rows those imports wrote;
- the [activity log](../realtime-and-collaboration/activity-log.md)'s entries older than `activity_log_retention`, for a panel that sets one; without it, the log keeps every entry;
- the discussion messages of deleted records;
- the drafts of [collaborative fields](../realtime-and-collaboration/collaborative-editing.md) that nobody edited within `collaboration_draft_retention`, 30 days unless set;
- the [personal access tokens](../ai-and-apis/access.md) of AI clients that expired or were revoked more than a day before, for panels with `access_tokens::<AccessToken>()`;
- OAuth authorization codes and tokens that expired or were revoked more than a day before, for panels with `oauth_store::<OAuthClient>()` and `Mcp::new().oauth()`;
- the [assistant](../ai-and-apis/assistant.md)'s conversations older than its retention.

For each panel it prints the number of stale files deleted. Enabled activity logs, discussions and collaborative drafts add their own counts.

A file or an entry that can't be deleted is reported to the error log, the rest is deleted, and the command exits with `1`, so the scheduler records the failure. The next run tries again. A failed deletion never fails a user's request.

On Laravel Cloud, turn the environment's scheduler on and it runs `schedule:run` for you. When several servers each run the scheduler, add `.on_one_runner()` to each of these tasks, with a `CACHE_STORE` they share, so only one server runs each per minute.

## See also

- How-to: [Run long actions in the background](../actions/queued-actions.md)
- How-to: [Import records](../resources/imports.md)
- How-to: [Store uploads and files](files.md)
- Testing: [Test exports and imports](../testing/exports-and-imports.md)
