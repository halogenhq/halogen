---
title: Run long actions in the background
description: Queue record and bulk actions, track their progress, cancel pending jobs and receive a database notification when work finishes.
type: how-to
related:
  - actions/bulk-actions
  - deployment/workers
  - notifications/database
  - testing/actions
prerequisites:
  - actions
filament: BulkAction
---

Let the team archive a large product selection and leave the page while the worker finishes. Configure [database notifications](../notifications/database.md) so the user can read the outcome later.

## Queue the action

Add `ActionDefinition::queued` to a record, bulk or collection action. `ArchiveSelected` asks for confirmation, excludes archived products and checks `ProductPolicy::update` before changing a product's status.

::include[../../../rust/examples/shop/src/docs/actions/queued_actions.rs#actions/queued-actions/1]{meta='title="src/admin/actions/archive_selected.rs"'}

The request checks access and input before dispatch. A record action creates one job. A bulk run fixes the selected route keys in groups of 100, up to 100,000 records. A collection action puts its selection in one job and keeps the resource's collection limit.

A [relation manager](../resources/relation-managers.md) can queue row and toolbar actions through its own jobs. The worker restores each job by type. A resource or manager generic over the panel user can't supply those jobs, so its queued endpoints return `404`.

## Recheck access when jobs run [#how-a-queued-run-goes]

A job restores the originating panel and tenant. `is_panel::<P>()` identifies that panel. The worker reloads the user and records and checks panel entry and action access again. It skips a product that has disappeared or fallen outside the user's access.

For a manager, the worker also checks `update` on the owner and `view_any` on the related resource. Each record must still belong to the owner and pass the related resource's `update` check.

Password confirmation carries over from the request. The 20-second limit for bulk work inside a request doesn't apply to the worker.

## Follow and cancel a run

Watch the bar below the top navigation. The panel receives progress on the user's broadcast channel or polls when broadcasting is off. Cancellation skips jobs that haven't started. Completed writes stand.

The database notification counts successes, refusals, failures and records left unattempted. Set the bulk notification titles to name the operation in that report.

## Choose options that work on the queue [#know-what-a-queued-action-cant-do]

Leave downloads, optimistic patches and automatic Undo off a queued definition. Combining them produces this boot error.

```text
the action `archive-selected` runs on the queue, after the request: it can't download a file, show its outcome at once or offer an undo
```

Enable `database_notifications` on every panel that registers queued actions. The boot check identifies the resource or manager that needs it.

```text
the `products` resource's `archive-selected` runs on the queue and tells its user how it went in a database notification: add `database_notifications` to the panel
```

## Run the workers

Run `queue:work` on the configured connection. [Worker deployment](../deployment/workers.md) covers supervision and restarts after a release.

With a queue fake, `assert_action_queued::<A>()` checks dispatch from a resource or manager. For a resource, `queued_run::<R, _>()` gives [tests](../testing/actions.md) the jobs and callback so you can change access before execution.

## See also

- How-to: [Act on many records](bulk-actions.md)
- How-to: [Broadcast live updates](../realtime/set-up.md)
- Reference: [Action definitions and results](reference.md)
- Explanation: [The life of a write](../concepts/writes.md)
