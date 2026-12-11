---
title: Test actions
description: Run typed actions and inspect their records, outcomes, modals, notifications and queued work.
type: how-to
related:
  - testing/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - testing/set-up
---

Run Shop's shipping actions through HTTP and check what they store. [Set up the tests](set-up.md) first, and register each action in the place it belongs.

## Run a record action

`call_action::<R, A>(key, input)` takes a route key and the action's typed input. Follow its redirect to read the notifications, then query storage. The compiler checks the action's kind and its resource; a matching action that the place doesn't register answers `404`, a denied run `403` and a record outside the scope `404`.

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

Each place has its visibility assertions: the record's, the selection bar's, the header's on every resource page, and a page's. `assert_record_action_disabled::<A>(key, tooltip)` checks a disabled trigger and its tooltip, and `assert_page_action_disabled::<A>(tooltip)` the same in a page's header, with `assert_page_action_enabled::<A>()` beside it. The label and color assertions search groups too, and resolve catalog labels in the request's locale. A URL action is checked by its URL.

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

`call_bulk_action` sends the keys you name. Check each record's `Outcome` with `assert_outcome`; `bulk_outcome()` keeps the selection's order and each reason, and `assert_partial()` checks a partial result. The matching-selection helpers send the list's search, filters and tab, with the deselected keys left out. `call_bulk_collection_action` runs a collection action once over the selection. The handler decides which records it skips: Mark as shipped skips a delivered order rather than the test filtering it out.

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

`call_resource_action`, `call_page_action`, `call_form_action` and `call_page_form_action` serve the other places. A form action takes `FormData` and answers a patch without saving; `record(key)` selects the Edit form.

Check `assert_set`, `assert_not_set`, `patch`, the notification and the redirect. A missing action answers `404`, a denied or disabled run `403`, and an exceeded limit `429`. Fake external HTTP services with the framework's client fake.

## Open an action's modal

`action_modal::<R, A>(key, version)` asks for the list's `actionModal` prop as the page does when the modal opens: an Inertia partial reload for the asset version that a full visit's `version` holds. Read it with `assert_halogen_partial_reload()`. The modal holds the fill and the content under the run's authorization, so a denied user gets `403`, and `footerActions` holds each footer action's state on the record.

`footer_action_modal::<R, A, F>(key, parent, version)` opens the modal of a footer action `F`, filled from the parent modal's `parent` input, valid or not. `call_footer_action::<R, A, F>(key, input)` runs it at the parent's endpoint, as `restock.restock-and-activate`, under `F`'s own authorization.

## Test a halted run

Check `assert_action_halted()` and the danger notification. A client error from a handler rolls back its writes; a danger result or a refusal by the rate limit also halts the run and keeps the modal's input. Check storage when the rollback matters.

## Test a redirect or a download

`assert_redirect_to` checks a local redirect. An external Inertia redirect answers `409` with `x-inertia-location`. A download gives a signed location: visit it to run the download and check its filename. The link works once.

## Undo a run

Read `undo_url()` and post through `undo(&url)` as the original user. Only the records whose versions still match are restored. The URL answers `404` after its use, after ten minutes, for another user and after `forget_undo`. Start an event fake after the original run, so the undo's listener receives that run.

A toast's reversal action has its URL in `toast_action_url("restore")`; `assert_no_toast_action` checks that a denied role gets none.

## Send the record as the user saw it

`versions([(key, version)])` supplies the versions that an action with `requires_version` compares. A list gives each record's version under `recordActions`, and the Edit page under `record.version`. A stale record stays unchanged and the run is refused; a bulk action carries on with the other records.

## Test a queued action

Under `queue::fake()`, check `assert_action_queued::<A>()` and `assert_bulk_batch(n)`. A job of a bulk action holds at most 100 records, and a record or collection run is one job. `queued_run` returns the jobs and the completion callback, for `app.job` and `app.callback(...).finally()`.

Change the user's access between the dispatch and the run to test that the job authorizes again. Jobs restore the panel's and the tenant's context. Without a fake, the test's synchronous queue runs everything during the request; check the records and the completion notification.

## Validate an action's input without running it

Send `precognition: true` and `precognition-validate-only`. Valid input answers `204` and invalid input `422`, and neither runs the action.

## Open an action from a link

Build `action_url::<A>(&key)` inside the panel's scope. Visit it, then reload `actionModal` to read the modal. A denied action and an action without a modal open none.

## Run one action in several panels

Select each panel before the action's helper; its access, locale and registration apply. A panel that doesn't register the action answers `404`.

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Testing helpers and assertions](../testing/reference.md)
