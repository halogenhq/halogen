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

Run each action as a user of each role, the way its button sends it, and assert on what it wrote and what the user was told.

Before you start: [Set up tests](set-up.md), and an action, as [Write an action](../actions/write-an-action.md) builds Shop's **Mark as shipped**.

## Run a record action

`call_action::<R, A>(key, input)` does what the button of `A`, a record action of the resource `R`, does: it runs `A` on the record whose route key is `key`, with the input the action's modal collects. Follow the redirect to read the toast:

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

When the record doesn't offer the action, because its `authorize`, its `visible` closure or the policy keeps it from the user, the run answers `403`, since no page of the panel would send it. A record that the resource's query scope leaves out answers `404`. Naming an action that does not implement this resource’s action trait, or an action of another kind, fails to compile, and an input of another type than the action's `Input` doesn't either.

An action type that implements the trait but is not registered on this resource answers `404`. The built-in actions run the same way: `EditAction`, `ViewAction`, `DeleteAction`, `ReplicateAction`, `RestoreAction`, `ForceDeleteAction` and `ImpersonateAction`.

## Check what the page offers

The list tells the table which actions each row shows, and the action assertions read it. They take the action as a type and the record by its route key, and look at its row on the list or the header of its edit and View pages:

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

A record action is shown, hidden or disabled on each row. Its `visible` closure or its authorization hides it, and its `disabled` closure disables it, as does its authorization under `authorization_tooltip`, which turns the denial into the tooltip: pass `assert_record_action_disabled::<A>(key, tooltip)` that tooltip, or `None`. A bulk action is visible when the selection bar would offer it: the toolbar lists it, in a group or on its own, and a record on the page allows it.

`assert_header_action_visible` reads the header of the resource's list, create, edit and View pages. `assert_page_action_visible` reads the header of a schema page, a custom page or a dashboard. `assert_action_has_label` and `assert_action_has_color` look through every list of actions on the page, groups included, and a label reads in the page's locale. A [URL action](../actions/url-actions.md) is a value rather than a type, so `assert_record_action_has_url(&action, key, url)` takes it as the resource adds it.

## Run a bulk action

`call_bulk_action::<R, A>(keys, input)` runs a bulk action on the records with the given route keys, as the selection bar does. A bulk run rejects each record the action doesn't allow, writes the others, and its toast sums up what happened:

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

After a bulk run, the page it leads to records the outcome of every selected record. `assert_outcome(key, outcome)` checks one against `Outcome::Succeeded`, `Rejected`, `Failed` or `NotAttempted`, and `bulk_outcome()` returns them all, in selection order, each with the record's title and the reason. `assert_partial()` checks a run that did part of its work, which its warning toast reports, as a run that returned [`ActionResult::partial`](../actions/results.md).

The other ways to select send their own requests:

- `call_bulk_action_on_matching::<R, A>(input)` runs on every record that the panel's `search`, filters and tab match, as after **Select all**; `query([("tab", "pending")]).call_bulk_action_on_matching::<OrderResource, MarkSelectedAsShipped>(())` ships every pending order;
- `call_bulk_action_on_matching_except::<R, A>(except, input)` runs on every match but the records whose keys are in `except`, as after **Select all** and deselecting some rows;
- `call_bulk_collection_action::<R, A>(keys, input)` runs a [collection action](../actions/bulk-actions.md) once on the whole selection.

## Run an action from a header, a page or a form

Each other kind of action has a helper that matches its button:

| Helper | Runs |
|---|---|
| `call_resource_action::<R, A>(input)` | A [resource action](../actions/placing-actions.md) in the list's header, on no record |
| `call_page_action::<P, A>(input)` | An action in the header of a schema page, a custom page or a dashboard (see [Test pages, dashboards and widgets](pages-and-widgets.md)) |
| `call_form_action::<R, A>(input)` | A [form action](../forms/form-actions.md) on the resource's form, with the form's state as a `FormData` of the model; `record(key)` makes it the edit page's |
| `call_page_form_action::<P, A>(input)` | A form action on a schema page's form, with a `FormData` of the page's data |

A form action's run leaves the form unwritten, and answers a `FormStateResponse`, as a [live field](forms.md#change-a-live-field)'s change does: `assert_set(column, value)` for a value it wrote, `assert_not_set(column)` for a field it didn't touch, and `patch()` for its whole change. The framework's `assert_json_path` finds its toast under `notification` and its redirect under `redirect`. It answers `404` for an action the page doesn't show the user, `403` when its `authorize`, `visible` or `disabled` refuses them or the policy doesn't let them save the form, and `429` past its `rate_limit`. An action that calls a service through `laravel::http::client` is tested over the framework's `client::fake()`, which answers in the service's place and records each request.

## Test a halted run

Two things halt an action: `handle` failing with a client error, such as `laravel::abort_with(409, "..")`, which rolls back its writes, and `handle` returning `ActionResult::danger(..)`. Going over the action's rate limit halts it too, with `429`. The user is back on the page with a danger toast, the modal still open with their input. On the page the run leads to, `assert_action_halted()`, Filament's `assertActionHalted`, checks this, beside `assert_notified(Status::Danger, ..)` for the message.

## Test a redirect or a download

A result that [leaves the page](../actions/results.md) through `redirect` answers with a redirect, which `assert_redirect_to` checks; `ReplicateAction` leads to the copy's edit page. A result that leaves with a full page load, as `redirect_external`, answers an Inertia request, one with the `x-inertia: true` header, with `409` and the target in `x-inertia-location`.

A [download](../actions/results.md) takes two requests, in a test as in the browser. To an Inertia request, the run answers `409` with a signed link in `x-inertia-location`. One `app.get(link)` then runs the action and answers with the file, which the framework's `assert_download("packing-slip-10263.pdf")` checks, and a second visit finds nothing.

## Undo a run

The toast of an [undoable](../actions/undo.md) run offers **Undo**, and `undo_url()` reads the URL it posts to from the page the run leads to, or panics when no toast offers one. Post to it as the user who ran the action, and assert on the toast of the page it goes back to. The undo writes back each record's earlier values where its version still matches, keeps the records that changed since and says so in its toast, and dispatches `RecordUpdated` for what it writes.

An undo works once, for the user who ran the action, until its toast closes or it expires: a second post answers `404`, and so do another user's post, a post after `app.delete(&undo)`, which a toast that closes without its **Undo** sends, and a post after ten minutes, which the framework's `app.travel(..)` reaches. The run's write events must reach the panel's listener for the run to offer an undo, so a test that fakes the events starts the fake after the run.

A run undone by another action, such as a soft-deleting resource's delete, offers that action in its toast by name: `toast_action_url("restore")` reads its URL, which the test posts `{}` to as the toast's button does, and `assert_no_toast_action("restore")` checks that the toast doesn't offer it, as to a user the policy refuses a restore.

## Send the record as the user saw it

An action that [requires the version](../actions/optimistic.md) checks one that the run sends. `versions([(key, version)])` gives the versions the page showed, by route key, and the record actions and bulk actions that follow send them. The page shows a record's version in its row's action state, as `recordActions.<key>.<action>.version`, or as `record.version` on the edit page. A run over a record that changed since writes nothing and answers with a danger toast, as "The order changed since you opened it.", and a bulk run rejects that record.

## Test a queued action

A [queued action](../actions/queued-actions.md) dispatches a queue batch, which the framework's queue fake holds without running. `QueueAssertions` reads it: `assert_action_queued::<A>()` checks that a run of `A` was queued, and `assert_bulk_batch(n)` that it was queued in `n` jobs, one for each chunk of at most 100 selected records, and one for a record action or a collection action. `queued_run::<R, _>()` returns the run's jobs and its batch's callback, which the framework's `app.job(job)` and `app.callback(finished).finally()` run as a worker would, so a test can change the records or the user's access between them, and check that each job authorizes its records again.

The run keeps the panel and the tenant of the request that queued it, and each job and the callback enter them before they read anything. Without the queue fake, the tests' `sync` queue runs the jobs and the callback inside the request, and the test asserts on the records and the [database notification](events-and-notifications.md#assert-a-database-notification) that ends the run.

## Validate an action's input without running it

With the framework's Precognition headers, `precognition: true` and a `precognition-validate-only` that lists the fields to check, a run only validates, as a modal's step does before it goes on. Nothing runs: valid input answers `204`, and invalid input `422` with the fields' errors.

## Open an action from a link

A resource's `action_url::<A>(&key)` addresses the list that [opens the action's modal](../actions/linking.md) on one record. It reads the request's panel and tenant, so a test builds it inside `scope`, as [Open a create page with values](resources.md#open-a-create-page-with-values) shows. Visit it, reload the `actionModal` prop as the modal does when it opens, with `reload_only(&["actionModal"])`, and assert on what the modal shows. An action without a modal opens nothing from a link, and a user the action refuses gets no modal.

## Run one action in several panels

An action is a type, and each [panel](../panels/multiple-panels.md) that shows it decides where. `app.halogen().call_action::<OrderResource, A>(..)` runs it in the panel at `/admin`, and `app.halogen().panel::<Warehouse>().call_action::<PackingResource, A>(..)` in the panel `Warehouse`, under that panel's access, policy and locale. A panel that doesn't list the action answers its run with `404`.

## See also

- Guide: [Write an action](../actions/write-an-action.md)
- Guide: [Run actions on a selection](../actions/bulk-actions.md)
- Reference: [Built-in actions](../actions/built-in-actions.md)
- Testing: [Test events, notifications and realtime](events-and-notifications.md)
