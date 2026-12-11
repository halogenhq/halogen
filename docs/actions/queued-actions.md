---
title: Run long actions in the background
description: Queue record and bulk actions, track their progress, cancel pending jobs and receive a database notification when work finishes.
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

Run slow actions in the background so users can continue working, track progress and cancel work that has not started.

Before you start: configure [database notifications](../notifications/database.md) for completion summaries and run a [queue worker](../production/workers.md).

## Queue the action

Add `ActionDefinition::queued()` to move the handler's work onto the queue. This action archives selected products:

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
            .visible_using(|product: &Product| product.status != ProductStatus::Archived)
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

The action keeps the same authorization, input and handler as an in-request run. Record actions and [collection actions](bulk-actions.md#handle-the-selection-in-one-call) also accept `queued()`.

## Dispatch and authorize the work [#what-the-request-does-and-what-the-jobs-do]

The request authorizes the run, validates input, applies the [rate limit](rate-limits.md) and dispatches a queue batch. It returns before the jobs finish.

| Kind | Jobs and selection limit |
|---|---|
| Record action | One job |
| Bulk action | Frozen route keys in chunks of 100; at most 100,000 records |
| Collection action | One job for the allowed selection, under `max_selectable_records` |

Jobs check panel access, validate input and authorize records again. Records the user cannot act on by execution time are skipped. A relation manager's jobs also check owner access and the related resource policy.

Jobs retain the originating panel and tenant. `halogen::is_panel::<P>()` reflects that panel during execution. [Password confirmation](confirmation.md#ask-for-the-password-first) happens in the request and carries into its jobs. The resource and relation manager macros generate jobs and batch callbacks in the application crate.

In-request bulk runs have a 20-second processing budget. Queued jobs do not use that budget, allowing longer selections to finish.

## Follow and cancel a run

While work continues, every panel page shows progress below the top bar and offers cancellation. A panel with [broadcasting](../realtime-and-collaboration/set-up.md) receives progress on the user's channel; other panels poll.

Cancellation skips jobs that have not started. At completion, a database notification summarizes successes, skipped records and reasons, and records not attempted, including cancelled work. It uses any configured [bulk notification titles](bulk-actions.md#report-each-records-outcome).

## Choose options that work on the queue [#know-what-a-queued-action-cant-do]

A queued action cannot download a file, patch a row optimistically or offer an automatic undo. Combining `queued` with `downloads`, `optimistic` or `undoable` panics during registration:

```text
the action `archive-selected` runs on the queue, after the request: it can't download a file, show its outcome at once or offer an undo
```

Registering a queued action without `database_notifications()` also prevents boot because completion needs a notification destination.

## Run the workers

Start `queue:work` on the application's queue connection to process action batches. [Run queue workers, the scheduler and pruning](../production/workers.md) covers worker operation.

For tests, the `sync` connection executes jobs and callbacks during the request, allowing assertions on records and notifications. With `laravel::queue::fake()`, use `assert_action_queued::<ArchiveSelected>()` and `assert_bulk_batch(n)` to check dispatch. `queued_run::<ProductResource, _>()` exposes jobs and the callback for tests that change records or access before execution. See [Test actions](../testing/actions.md).

## See also

- How-to: [Act on many records](bulk-actions.md)
- How-to: [Run queue workers, the scheduler and pruning](../production/workers.md)
- Reference: [`queued`](reference.md#how-the-run-behaves)
- Testing: [Test actions](../testing/actions.md)
