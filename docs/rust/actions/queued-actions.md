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

Move a long action to the queue while the team keeps using the panel. Configure [database notifications](../notifications/database.md) first so completion has a stored destination.

## Queue the action

Set `queued` on a record, bulk or collection action:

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
            .visible_with(|product: &Product| product.status != ProductStatus::Archived)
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

The request checks input and access before dispatching a batch. A record action creates one job. Bulk actions freeze route keys in chunks of 100, up to 100,000 records. A collection action creates one job and retains the resource's collection-selection limit.

The same action queues from a [relation manager](../resources/relation-managers.md)'s rows or toolbar: the manager has jobs of its own. A worker restores a job by its type, so a resource or a manager generic over the panel's user can't queue, and its queued actions answer `404`.

## Recheck access when jobs run [#how-a-queued-run-goes]

Jobs reload the user and records, check panel admission and repeat action authorization. A record that becomes unavailable or forbidden while waiting is skipped. A relation manager's job binds the manager to its owner again, as the owner's edit page does: the owner's `update` ability and the related resource's `view_any` must still allow it, and each record must still be one of the owner's, under the related resource's `update` ability.

The batch retains its originating panel and tenant. `is_panel::<P>()` therefore identifies that panel during execution. Password confirmation occurs in the request and carries into its jobs. Queued work doesn't use the in-request bulk action's 20-second budget.

## Follow and cancel a run

The panel shows progress below the top bar. Broadcasting delivers progress on the user's channel; otherwise the panel polls. Cancellation skips jobs that haven't started and doesn't undo completed writes.

The completion notification reports successes, refusals, failures and work not attempted. Bulk notification titles apply to that summary.

## Choose options that work on the queue [#know-what-a-queued-action-cant-do]

Downloads, optimistic patches and automatic Undo cannot be combined with queued actions. Registration reports the incompatible option:

```text
the action `archive-selected` runs on the queue, after the request: it can't download a file, show its outcome at once or offer an undo
```

A panel without database notifications fails boot when one of its resources or relation managers has a queued action, naming each:

```text
the `products` resource's `archive-selected` runs on the queue and tells its user how it went in a database notification: add `database_notifications` to the panel
```

## Run the workers

Run `queue:work` against the application's configured connection. Apply the deployment guidance for [workers and pruning](../deployment/workers.md), including worker restarts after releases.

Use the queue fake and `assert_action_queued::<A>()` to test dispatch without executing background work, from a resource or a relation manager. `queued_run::<R, _>()` exposes a resource's generated jobs and callback for tests that change access between dispatch and execution. [Test actions](../testing/actions.md) covers those assertions.

## See also

- How-to: [Act on many records](bulk-actions.md)
- How-to: [Broadcast live updates](../realtime/set-up.md)
- Reference: [Action definitions and results](reference.md)
- Explanation: [The life of a write](../concepts/writes.md)
