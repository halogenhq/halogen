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

Run a worker alongside the [application server](deployment.md) to finish queued operations. Schedule recovery and cleanup so interrupted imports can resume and temporary files have a bounded lifetime.

## Run a queue worker

Supervise the release binary on the same queue connection the application uses. Restart workers with each release. A `sync` connection runs jobs inside the request and triggers a doctor finding outside development.

```shell
./halogen-shop queue:work
```

| Work | What to expect on the queue |
|---|---|
| Account mail | Password resets, verification links, address changes and email codes. |
| [Queued actions](../actions/queued-actions.md) | A job for a record or collection, or chunks of 100 for a bulk action, followed by a database notification. |
| [Queued and Excel exports](../resources/exports.md) | Plan the keys, process ranges of 10,000 records in a batch, assemble the file and notify the user. |
| [Imports](../resources/imports.md) | A durable workflow dispatches batches of row chunks and sends the result. |
| Broadcasting | Deliver events after a write commits. |
| [Discussions](../realtime/discussions.md) | Deliver discussion notifications. |

Relation managers use the same import and export jobs over the owner's related records.

## Check access when jobs run

Jobs restore the originating panel and tenant. Actions, imports and exports recheck panel access and tenant membership. Queued actions check each record again. A manager's import or export binds the manager to its owner as the owner's editor does.

Freezing export keys keeps records in the same range while other writes continue. Workbook assembly uses `TMPDIR` or `/tmp` before storing the file. Size that space for the largest workbook you allow.

## Give imports their tables

Install the workflow and receipt migrations before enabling imports. Check the command's report for missing job batch tables from `laravel::queue::tables!()` and missing database notifications.

```shell
./halogen-shop halogen:install --imports
./halogen-shop migrate
```

The installer skips the workflow migration if a migration already declares the workflow tables. Otherwise the migration consists of this macro call.

::include[../../../rust/examples/shop/database/migrations/2026_12_10_019001_create_workflow_tables.rs#deployment/workers/3]{meta='title="database/migrations/2026_12_10_019001_create_workflow_tables.rs"'}

The second migration gives `imported_rows` a primary key over the import ID and line number.

::include[../../../rust/examples/shop/database/migrations/2026_12_10_019002_create_imported_rows_table.rs#deployment/workers/4]{meta='title="database/migrations/2026_12_10_019002_create_imported_rows_table.rs"'}

Each row commits with its receipt. A repeated job can skip the lines it already wrote. [The doctor](doctor.md#the-imports-tables) checks the receipt table on each importing model's connection and the workflow tables for the default database store.

List an import's runs by its workflow's name, the path of the type that the macro generates beside the resource or the manager, as [Imports](../resources/imports.md) describes. Use a run's ID for the operation you need. Cancellation stops further dispatch, though an active chunk can finish. Retry resumes a failed step with its input and receipts.

```shell
./halogen-shop workflow:list --name=app::admin::resources::products::ProductResourceImport
./halogen-shop workflow:cancel 0198c3a0-7d6e-7c41-9a55-2f1f6f2f7a10
./halogen-shop workflow:retry 0198c3a0-7d6e-7c41-9a55-2f1f6f2f7a10
```

Users can also follow and cancel imports in their queued runs.

## Scheduled pruning [#schedule-halogenprune]

Invoke `schedule:run` every minute. Register `schedule` with `#[schedule::tasks]` to prune panel data hourly, recover workflows every five minutes and prune workflow history daily.

::include[../../../rust/examples/shop/docs/deployment/tests/samples/workers.rs#deployment/workers/6]{meta='title="src/console/mod.rs"'}

With several schedulers, use `on_one_runner()` and a shared cache. These are the removal rules for `halogen:prune`.

| Data | When pruning removes it |
|---|---|
| Pending uploads | Unclaimed for more than one day. |
| Exports, imports and abandoned working files | Past [file retention](files.md#keep-export-files-for-as-long-as-you-need), seven days by default. Import receipts go with their import. |
| [Activity history](../resources/activity-log.md) | Past `activity_log_retention` if configured. Otherwise keep it. |
| Discussion messages | The associated record was deleted. |
| [Collaborative drafts](../realtime/collaborative-editing.md) | Idle beyond `collaboration_draft_retention`, 30 days by default. |
| [Personal access tokens](../integrations/access.md) | Expired or revoked more than a day ago. |
| OAuth codes and tokens | With an OAuth store, expired or revoked more than a day ago. |

The command reports removals and continues after listing or deletion errors. Errors give an exit status of `1`. The next run retries remaining data without interrupting user requests.

## See also

- Reference: [Production checklist](checklist.md)
- How-to: [Check a release with halogen:doctor](doctor.md)
- Testing: [Test events and collaboration](../testing/events-and-notifications.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
