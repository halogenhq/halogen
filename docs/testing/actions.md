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

Run actions through their HTTP endpoints and check the resulting records, notifications and outcomes for each role.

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

`call_action::<R, A>(key, input)` runs action `A` on resource `R`, using the record's route key and the action's `Input`. Follow its redirect to inspect the toast, then read the stored record to check its writes.

An action's authorization or visibility denial returns `403`; an out-of-scope record returns `404`. The compiler checks the resource's action trait, action kind and input type. A compatible action type absent from the resource's registration returns `404` at runtime.

Run [built-in actions](../actions/built-in-actions.md) the same way, including `EditAction`, `ViewAction`, `DeleteAction`, `ReplicateAction`, `RestoreAction`, `ForceDeleteAction` and `ImpersonateAction`.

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

Record-action assertions inspect the list row or the record page's header by action type and route key. Authorization and `visible` can hide an action; `disabled` disables it. With `authorization_tooltip`, a denial disables the action and supplies its tooltip. Check that with `assert_record_action_disabled::<A>(key, tooltip)`, using `None` when there is no tooltip.

Bulk visibility requires a toolbar entry and an allowed record on the page. `assert_header_action_visible` checks resource-page headers; `assert_page_action_visible` checks schema pages, custom pages and dashboards. Label and color assertions search action groups too, and labels use the page's locale.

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

`call_bulk_action::<R, A>(keys, input)` sends an explicit selection. A per-record bulk action can succeed for some records and reject others. Read `assert_outcome(key, outcome)` for `Succeeded`, `Rejected`, `Failed` or `NotAttempted`. `bulk_outcome()` returns all outcomes in selection order, with titles and reasons. `assert_partial()` checks the partial-run flag used by [`ActionResult::partial`](../actions/results.md).

For other selection modes, use:

- `call_bulk_action_on_matching::<R, A>(input)` for every match of the preceding search, filters and tab;
- `call_bulk_action_on_matching_except::<R, A>(except, input)` to exclude deselected keys from those matches;
- `call_bulk_collection_action::<R, A>(keys, input)` for a [collection action](../actions/bulk-actions.md) that runs once over the selection.

## Run an action from a header, a page or a form

| Helper | Placement and input |
|---|---|
| `call_resource_action::<R, A>(input)` | [Resource header](../actions/placing-actions.md), without a record |
| `call_page_action::<P, A>(input)` | Header of a [page or dashboard](pages-and-widgets.md) |
| `call_form_action::<R, A>(input)` | [Resource form](../forms/form-actions.md), with model `FormData`; add `record(key)` for edit |
| `call_page_form_action::<P, A>(input)` | Schema-page form, with its data's `FormData` |

Form actions return `FormStateResponse` without saving the form, like a [live-field change](forms.md#change-a-live-field). Check changed values with `assert_set`, untouched values with `assert_not_set`, and the complete change with `patch`. Read `notification` and `redirect` through `assert_json_path`.

An unregistered form action returns `404`. Action authorization, visibility, disabled state and form-save policy denials return `403`; exceeding `rate_limit` returns `429`. Use the framework's `client::fake()` for actions that call an HTTP service.

## Test a halted run

`assert_action_halted()` checks the halted flag on the destination page. A client error from `handle`, including `abort_with`, rolls back the action's writes and produces a danger toast. `ActionResult::danger(..)` and rate-limit refusals also halt the run. The modal retains its input. Assert the flag alongside `assert_notified(Status::Danger, ..)`.

## Test a redirect or a download

Check an action's [redirect result](../actions/results.md) with `assert_redirect_to`. An external redirect answers an Inertia request with `409` and `x-inertia-location`; set `x-inertia: true` to exercise it.

A download also answers the Inertia run with `409` and a signed location. Visit that location with `app.get` to execute the action and download the file, checked by `assert_download("packing-slip-10263.pdf")`. The link works once.

## Undo a run

Read an [undoable action's](../actions/undo.md) URL with `undo_url()` on the destination page and post as the original user. Undo restores values only where record versions still match, reports intervening changes in its toast, and dispatches `RecordUpdated` for restored records.

The URL returns `404` after use, after ten minutes, for another user, or after `app.delete(&undo)` dismisses it. Use `app.travel(..)` for expiry checks. The original write events must reach the undo listener: start an event fake after the original run when testing undo.

For an action-based reversal such as restoration after a soft delete, read `toast_action_url("restore")` and post `{}`. Use `assert_no_toast_action("restore")` for a role denied that action.

## Send the record as the user saw it

For an action that [requires a version](../actions/optimistic.md), set `versions([(key, version)])` before the run. List rows carry it in `recordActions.<key>.<action>.version`; edit pages use `record.version`.

If the record changes between read and run, the action writes nothing and returns a danger toast. A bulk run rejects the stale record and can continue with others.

## Test a queued action

Hold a [queued action](../actions/queued-actions.md) with the framework queue fake. `assert_action_queued::<A>()` checks its action type; `assert_bulk_batch(n)` checks the job count. Per-record bulk jobs contain at most 100 selected records; record and collection actions use one job.

`queued_run::<R, _>()` returns the jobs and completion callback. Run them with `app.job(job)` and `app.callback(finished).finally()` to test worker behavior, including access or record changes after dispatch. Each job reauthorizes its records and enters the original panel and tenant context.

Without a queue fake, the test's `sync` queue executes the jobs and callback during the request. Check the stored records and completion [database notification](events-and-notifications.md#assert-a-database-notification).

## Validate an action's input without running it

Send `precognition: true` and `precognition-validate-only` naming the fields to validate. Valid input returns `204`, invalid input returns `422`, and the action does not run.

## Open an action from a link

Build `action_url::<A>(&key)` inside the panel's `scope`, as in [create-page links](resources.md#open-a-create-page-with-values). Visit the [action link](../actions/linking.md), then fetch `actionModal` with `reload_only(&["actionModal"])` to inspect the modal. No modal opens for a denied action or an action without one.

## Run one action in several panels

Select each [panel](../panels/multiple-panels.md) before the action helper. `panel::<Warehouse>()` uses that panel's access, policy, locale and action registration. Exercise the same action through each panel that offers it; an absent registration returns `404`.

## See also

- Guide: [Write an action](../actions/write-an-action.md)
- Guide: [Run actions on a selection](../actions/bulk-actions.md)
- Reference: [Built-in actions](../actions/built-in-actions.md)
- Testing: [Test events, notifications and realtime](events-and-notifications.md)
