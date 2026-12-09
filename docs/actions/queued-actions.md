---
title: Run long actions in the background
description: Run an action on the queue instead of during the request, with progress under the top bar, a cancel button and a notification that sums up the run.
type: how-to
related:
  - actions/bulk-actions
  - production/workers
  - notifications/database
  - testing/actions
prerequisites:
  - actions
filament: BulkAction
---

Run an action whose work takes longer than a page should wait, such as archiving thousands of products or calling a slow carrier, on the queue: the user goes on working, watches its progress and can cancel it.

Before you start: the panel needs [database notifications](../notifications/database.md), which bring the user the run's summary, and the application needs a [queue worker](../production/workers.md).

## Queue the action

`queued()` runs an action on the queue rather than during the request. At the end of a season, the shop archives every product of a line it stops selling:

```rust,standalone_crate {title="src/admin/actions/archive_selected.rs"}
# use app::*;
use halogen::{Action, ActionDefinition, BulkAction, Icon};
use laravel::auth::Access;

use crate::admin::resources::ProductResource;
use crate::models::{Product, ProductPolicy, ProductStatus, User};

/// Takes the selected products off the store, a chunk of them at a time on the queue.
#[derive(Action)]
pub struct ArchiveSelected;

impl BulkAction<ProductResource> for ArchiveSelected {
    type Input = ();

    fn definition(definition: ActionDefinition<Product>) -> ActionDefinition<Product> {
        definition
            .label("Archive")
            .icon(Icon::Archive)
            .requires_confirmation()
            .visible(|product: &Product| product.status != ProductStatus::Archived)
            .queued()
    }

    async fn authorize(user: &User, product: &Product) -> laravel::Result<Access> {
        Ok(ProductPolicy::update(user, product))
    }

    async fn handle(
        product: &mut Product,
        _user: &User,
        _input: &(),
    ) -> laravel::Result<()> {
        product.update().status(ProductStatus::Archived).await
    }
}
# fn main() {}
```

The action is written as it would be for a run during the request: only `queued()` differs. A record action and a [collection action](bulk-actions.md#handle-the-selection-in-one-call) take it too.

## What the request does, and what the jobs do

The request validates the input, authorizes the run and counts it against the action's [rate limit](rate-limits.md), then dispatches a queue batch and answers at once. The batch's jobs check the panel's access rule, validate the input and authorize each record again, since the user may have lost access in between, and skip each record the policy refuses them by then:

- a record action runs as one job;
- a bulk action freezes the selected keys and runs them in chunks of 100 records, one job each, on up to 100,000 records rather than the table's `max_selectable_records`;
- a bulk collection action runs as one job over every selected record the user may run it on, under the table's `max_selectable_records`.

A run during the request stops after 20 seconds and counts the records it didn't reach as not attempted. A queued run has no such budget, which is the reason to queue an action over a long selection.

The jobs run in the panel and under the tenant of the request that queued them, so they find the action in the same panel's list, and `halogen::is_panel::<P>()` answers as it did in the request. A queued action that [requires a password confirmation](confirmation.md#ask-for-the-password-first) asks for it in the request that queues it, and its jobs run under that confirmation.

`#[halogen::resource]` generates each resource's job and batch callback in your crate, as it does its queries, and a relation manager's macro does the same for its own queued actions, re-authorized through the owner and the related resource's policy.

## Follow and cancel a run

While the run goes on, every page shows it under the top bar, with its progress and a button that cancels it. The progress arrives live on the user's channel in a panel that [broadcasts](../realtime-and-collaboration/set-up.md), and the page polls it otherwise. Cancelling skips the jobs that haven't started.

Once the run ends, a database notification sums it up as a toast would: what ran, what was skipped and why, and what wasn't attempted, the cancelled jobs' records included. The notification takes the action's [notification titles](bulk-actions.md#report-each-records-outcome) when it sets them.

## Know what a queued action can't do

A queued run answers before its work is done, so it neither downloads a file, nor shows its outcome at once, nor offers an undo. A queued action that sets `downloads()`, `optimistic` or `undoable()` panics while it is listed, so the panel doesn't boot:

```text
the action `archive-selected` runs on the queue, after the request: it can't download a file, show its outcome at once or offer an undo
```

A panel with a queued action and no `database_notifications()` doesn't boot either, since the run's summary would have nowhere to go.

## Run the workers

Queued actions run on the application's queue connection, through laravel-rust's batches, and a worker started with the `queue:work` command runs their jobs, in development and in production alike. [Run queue workers, the scheduler and pruning](../production/workers.md) covers running it.

In tests, the `sync` connection runs a run's jobs and its callback during the request, so a test asserts on the records and the notification directly. With `laravel::queue::fake()`, `halogen::testing` asserts that a run was queued with `assert_action_queued::<ArchiveSelected>()`, counts its jobs with `assert_bulk_batch(n)`, and hands the test its jobs and callback with `queued_run::<ProductResource, _>()`, to run one at a time while records or access change in between. [Test actions](../testing/actions.md) has the samples.

## See also

- How-to: [Act on many records](bulk-actions.md)
- How-to: [Run queue workers, the scheduler and pruning](../production/workers.md)
- Reference: [`queued`](reference.md#how-the-run-behaves)
- Testing: [Test actions](../testing/actions.md)
