---
title: Test actions
description: Run record, bulk, page and form actions, then check outcomes, halts, downloads, undo and queued work.
type: how-to
related:
  - actions/write-an-action
  - actions/bulk-actions
  - actions/queued-actions
  - testing/reference
prerequisites:
  - testing
  - actions
---

Run actions through their HTTP endpoints and check the records, notifications and outcomes they leave for each role.

Before you start: [Set up tests](set-up.md) and [write an action](../actions/write-an-action.md), such as Shop's **Mark as shipped**.

## Run a record action

```rust,no_run,test_harness {title="tests/mark_as_shipped.rs"}
use app::admin::actions::MarkAsShipped;
use app::admin::resources::OrderResource;
use app::models::{Order, OrderStatus, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn staff_ship_a_pending_order_once(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = create!(Order::factory() { number: "10263" }).await?;
    let panel = app.halogen();

    panel
        .call_action::<OrderResource, MarkAsShipped>(&order.number, ())
        .acting_as(&staff)
        .from(&panel.index_url::<OrderResource>())
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Order #10263 shipped.");
    let shipped = Order::find_or_fail(order.id).await?;
    assert_eq!(shipped.status, OrderStatus::Shipped);
    assert!(shipped.shipped_at.is_some());

    panel
        .call_action::<OrderResource, MarkAsShipped>(&order.number, ())
        .acting_as(&staff)
        .await
        .assert_forbidden();
    Ok(())
}
```

`call_action::<R, A>(key, input)` runs the action `A` on the resource `R`, with the record's route key and the action's `Input`. It posts to the action's ID, `…/10263/actions/mark-as-shipped`, which `#[derive(Action)]` derives from the type's name or `#[action(id = "..")]` declares. Follow its redirect to inspect the toast, then read the stored record to check its writes.

A denial by the action's authorization or visibility answers `403`; a record outside the scope answers `404`. The compiler checks the resource's action trait, the action's kind and its input's type. A compatible action type that the resource doesn't register answers `404` at runtime.

Run the [built-in actions](../actions/built-in-actions.md) the same way, `EditAction`, `ViewAction`, `DeleteAction`, `ReplicateAction`, `RestoreAction`, `ForceDeleteAction` and `ImpersonateAction` among them.

## Check what the page offers

```rust,no_run,test_harness {title="tests/mark_as_shipped.rs"}
use app::admin::actions::{MarkAsShipped, MarkSelectedAsShipped};
use app::admin::resources::OrderResource;
use app::models::{Order, OrderStatus, User};
use halogen::action::DeleteAction;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn only_an_open_order_offers_to_ship(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let pending = Order::factory().create().await?;
    let delivered = create!(Order::factory() { status: OrderStatus::Delivered }).await?;

    app.halogen()
        .index::<OrderResource>()
        .acting_as(&staff)
        .await
        .assert_halogen()
        .assert_record_action_visible::<MarkAsShipped>(&pending.number)
        .assert_record_action_hidden::<MarkAsShipped>(&delivered.number)
        .assert_record_action_hidden::<DeleteAction>(&pending.number)
        .assert_bulk_action_visible::<MarkSelectedAsShipped>()
        .assert_action_has_label::<MarkSelectedAsShipped>("Mark as shipped");
    Ok(())
}
```

The record action assertions find the action by its type and the route key in the list's row or the record page's header. Authorization and `visible` can hide an action; `disabled` disables it. With `authorization_tooltip`, a denial disables the action and gives its tooltip, which `assert_record_action_disabled::<A>(key, tooltip)` checks, with `None` when there is no tooltip.

A bulk action is visible with an entry in the toolbar and a record on the page that it may run on. `assert_header_action_visible` checks a resource page's header; `assert_page_action_visible` checks schema pages, custom pages and dashboards. The label and color assertions search action groups too, and labels take the page's locale.

A [URL action](../actions/url-actions.md) has no action type. Pass its value to `assert_record_action_has_url(&action, key, url)`.

## Run a bulk action

```rust,no_run,test_harness {title="tests/mark_as_shipped.rs"}
use app::admin::actions::MarkSelectedAsShipped;
use app::admin::resources::OrderResource;
use app::models::{Order, OrderStatus, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_selection_ships_its_open_orders(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let pending = Order::factory().create().await?;
    let delivered = create!(Order::factory() { status: OrderStatus::Delivered }).await?;
    let panel = app.halogen();

    panel
        .call_bulk_action::<OrderResource, MarkSelectedAsShipped>(
            [&pending.number, &delivered.number],
            (),
        )
        .acting_as(&staff)
        .from(&panel.index_url::<OrderResource>())
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "Mark as shipped: done for 1, skipped 1.")
        .assert_outcome(&pending.number, Outcome::Succeeded)
        .assert_outcome(&delivered.number, Outcome::Rejected);
    assert_eq!(
        Order::find_or_fail(pending.id).await?.status,
        OrderStatus::Shipped
    );
    Ok(())
}
```

`call_bulk_action::<R, A>(keys, input)` sends an explicit selection. A bulk action that runs per record can succeed for some records and refuse others. `assert_outcome(key, outcome)` reads `Succeeded`, `Rejected`, `Failed` or `NotAttempted`. `bulk_outcome()` returns every outcome in the selection's order, with titles and reasons. `assert_partial()` checks the partial run's flag that [`ActionResult::partial`](../actions/results.md) sets.

For the other ways of selecting, use:

- `call_bulk_action_on_matching::<R, A>(input)` for every match of the search, filters and tab before it;
- `call_bulk_action_on_matching_except::<R, A>(except, input)` to leave deselected keys out of those matches;
- `call_bulk_collection_action::<R, A>(keys, input)` for a [collection action](../actions/bulk-actions.md) that runs once over the selection.

## Run an action from a header, a page or a form

| Helper | Placement and input |
|---|---|
| `call_resource_action::<R, A>(input)` | The [resource's header](../actions/placing-actions.md), without a record |
| `call_page_action::<P, A>(input)` | The header of a [page or a dashboard](pages-and-widgets.md) |
| `call_form_action::<R, A>(input)` | The [resource's form](../forms/form-actions.md), with the model's `FormData`; add `record(key)` for an edit |
| `call_page_form_action::<P, A>(input)` | A schema page's form, with its data's `FormData` |

Form actions return a `FormStateResponse` and don't save the form, as a [live field's change](forms.md#change-a-live-field) doesn't. Check the changed values with `assert_set`, the untouched ones with `assert_not_set`, and the whole change with `patch`. Read `notification` and `redirect` through `assert_json_path`.

An unregistered form action answers `404`. A denial by the action's authorization, visibility, disabled state or the form's save policy answers `403`; a run past `rate_limit` answers `429`. Use the framework's `client::fake()` for an action that calls an HTTP service.

## Test a halted run

`assert_action_halted()` checks the halted flag on the destination page. A client error from `handle`, `abort_with` included, rolls back the action's writes and shows a danger toast. `ActionResult::danger(..)` and a rate limit's refusal halt the run too. The modal keeps its input. Assert the flag beside `assert_notified(Status::Danger, ..)`.

## Test a redirect or a download

Check an action's [redirect result](../actions/results.md) with `assert_redirect_to`. An external redirect answers an Inertia request with `409` and `x-inertia-location`; set `x-inertia: true` to exercise it.

A download also answers the Inertia run with `409` and a signed location. Visit that location with `app.get` to run the action and download the file, which `assert_download("packing-slip-10263.pdf")` checks. The link works once.

## Undo a run

`undo_url()` on the destination page reads an [undoable action's](../actions/undo.md) undo URL, and `undo(&url)` posts it, as the user who ran the action. The undo restores the values only where the records' versions still match, tells of changes made since in its toast, and dispatches `RecordUpdated` for the restored records.

The URL answers `404` once used, after ten minutes, for another user, or once `forget_undo(&url)` lets it go, as the toast does when it closes. Use `app.travel(..)` for the expiry. The original run's write events must reach the undo's listener, so start an event fake only after the original run when you test an undo.

For a reversal by an action, such as a restore after a soft delete, read `toast_action_url("restore")` and post `{}`. Use `assert_no_toast_action("restore")` for a role that may not restore.

## Send the record as the user saw it

For an action that [requires a version](../actions/optimistic.md), set `versions([(key, version)])` before the run. A list's rows carry it in `recordActions.<key>.<action>.version`; edit pages in `record.version`.

When the record changes between the read and the run, the action writes nothing and shows a danger toast. A bulk run refuses the stale record and can go on with the others.

## Test a queued action

Hold a [queued action](../actions/queued-actions.md) with the framework's queue fake. `assert_action_queued::<A>()` checks its action type; `assert_bulk_batch(n)` checks the number of jobs. A bulk action's jobs that run per record each hold at most 100 selected records; record and collection actions run in one job.

`queued_run::<R, _>()` returns the jobs and the callback that ends the run. Run them with `app.job(job)` and `app.callback(finished).finally()` to test what the worker does, access or records that change after the dispatch included. Each job authorizes its records again and enters the panel and tenant it came from.

Without a queue fake, the test's `sync` queue runs the jobs and the callback during the request. Check the stored records and the [database notification](events-and-notifications.md#assert-a-database-notification) that ends the run.

## Validate an action's input without running it

Send `precognition: true` and `precognition-validate-only` with the fields to validate. Valid input answers `204`, invalid input `422`, and the action doesn't run.

## Open an action from a link

Build `action_url::<A>(&key)` inside the panel's `scope`, as [create pages' links](resources.md#open-a-create-page-with-values) are. Visit the [action's link](../resources/linking.md), then fetch `actionModal` with `reload_only(&["actionModal"])` to inspect the modal. No modal opens for a denied action or an action without one.

## Run one action in several panels

Select each [panel](../panels/multiple-panels.md) before the action's helper. `panel::<Warehouse>()` takes that panel's access, policy, locale and registered actions. Run the same action through each panel that offers it; a panel that doesn't register it answers `404`.

## See also

- Guide: [Write an action](../actions/write-an-action.md)
- Guide: [Run actions on a selection](../actions/bulk-actions.md)
- Reference: [Built-in actions](../actions/built-in-actions.md)
- Testing: [Test events, notifications and realtime](events-and-notifications.md)
