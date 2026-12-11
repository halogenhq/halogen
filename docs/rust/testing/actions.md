---
title: Test actions
description: Run typed actions and inspect their records, outcomes, notifications and queued work.
type: how-to
related:
  - testing/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - testing/set-up
---

Run Shop’s shipping actions through HTTP and inspect what they store. Configure [tests](set-up.md) and register the action in its intended placement.

## Run a record action

`call_action::<R, A>(key, input)` takes a route key and the action’s typed input. Follow its redirect to read notifications, then query storage. The compiler checks action kind and resource compatibility; an unregistered compatible action returns `404`. Denials return `403`, scoped-out records `404`.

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

## Check what the page offers

Use record, bulk, header or page visibility assertions for the corresponding placement. `assert_record_action_disabled::<A>(key, tooltip)` checks a disabled trigger and optional denial tooltip. Label and color assertions also search groups and resolve catalog labels in the request locale. URL actions are checked by their value and destination.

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

## Run a bulk action

`call_bulk_action` sends explicit keys. Inspect each `Outcome` with `assert_outcome`; `bulk_outcome()` preserves selection order and reasons. Use `assert_partial()` for a partial result. Matching-selection helpers include current search, filters and tab, optionally excluding deselected keys. A collection-action helper runs once over the selection.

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

## Run an action from a header, a page or a form

Choose `call_resource_action`, `call_page_action`, `call_form_action` or `call_page_form_action` for the placement. Form actions take `FormData` and return a patch without saving; use `record(key)` for Edit.

Check `assert_set`, `assert_not_set`, `patch`, notification and redirect. Missing actions return `404`, denied or disabled runs `403`, and exceeded limits `429`. Fake external HTTP services with the framework client fake.

## Test a halted run

Check `assert_action_halted()` and the danger notification. Client errors from a handler roll back writes; a danger result or rate-limit refusal also halts the run and keeps modal input. Verify storage when rollback matters.

## Test a redirect or a download

Use `assert_redirect_to` for local redirects. External Inertia redirects return `409` with `x-inertia-location`. Downloads also give a signed location: visit it to execute the download and assert its filename. The link works once.

## Undo a run

Read `undo_url()` and post through `undo(&url)` as the original user. Only records whose versions still match are restored. The URL returns `404` after use, ten minutes, another user’s request or `forget_undo`. Start an event fake after the original run so the undo listener receives that run.

For toast reversal actions, read `toast_action_url("restore")`; assert absence with `assert_no_toast_action` for a denied role.

## Send the record as the user saw it

Supply `versions([(key, version)])` for actions requiring versions. Lists expose the version under `recordActions`; Edit exposes `record.version`. A stale record remains unchanged and produces a refusal. Bulk actions may continue with other records.

## Test a queued action

Under `queue::fake()`, check `assert_action_queued::<A>()` and `assert_bulk_batch(n)`. Per-record jobs hold at most 100 records; record and collection runs use one job. `queued_run` returns jobs and the completion callback for `app.job` and `app.callback(...).finally()`.

Change access between dispatch and execution to test reauthorization. Jobs restore panel and tenant context. Without a fake, the synchronous test queue runs everything during the request; inspect records and the completion notification.

## Validate an action's input without running it

Send `precognition: true` and `precognition-validate-only`. Valid input returns `204`, invalid input `422`; neither runs the action.

## Open an action from a link

Build `action_url::<A>(&key)` inside panel scope. Visit it and reload `actionModal` to inspect the modal. Denied actions and actions without a modal open none.

## Run one action in several panels

Select each panel before calling the action helper. Its access, locale and registration apply. A panel that does not register the action returns `404`.

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Testing helpers and assertions](../testing/reference.md)
