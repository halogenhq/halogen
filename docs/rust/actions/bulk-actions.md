---
title: Act on many records
description: Process selected records individually or together, enforce selection limits, and report partial results or roll back an atomic run.
type: how-to
related:
  - actions/queued-actions
  - actions/undo
  - tables/layout
  - testing/actions
prerequisites:
  - actions
filament: BulkAction
---

Let staff select several orders, ship the open ones and see how many the policy refused. Start with an orders table and a [shipping ability](write-an-action.md#what-a-run-checks) that checks one order.

## Write a bulk action

Implement `BulkAction<OrderResource>` for `MarkSelectedAsShipped`. Halogen calls `authorize` for each order and passes `handle` one mutable order and a shared reference to the validated input.

::include[../../../rust/examples/shop/docs/actions/src/bulk_actions.rs#actions/bulk-actions/1]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

The handler writes the status and shipment time and returns `laravel::Result<()>`. To generate this kind of action, pass `--bulk` and `--resource OrderResource` to `make:halogen-action`.

Export the action from `crate::admin::actions`. This `toolbar_actions` function takes and returns `BulkActions<OrderResource>`. Use its body in your resource to keep shipping visible and group deletion in a menu.

::include[../../../rust/examples/shop/docs/actions/src/bulk_actions.rs#actions/bulk-actions/2]{meta='title="src/admin/resources/orders.rs"'}

## Check and write each record [#how-a-bulk-run-goes]

Users can select individual rows or all matches except specific rows. For all matches, the server reapplies search and filters to the scoped resource query. It loads records in chunks of 100.

Each order must pass authorization, visibility and disabled checks. A refusal skips that order. With write transactions enabled, each order normally gets its own transaction. Halogen reloads and locks it and repeats authorization before the write.

A request has 20 seconds for bulk work. [Queue the action](queued-actions.md) when the selection can take longer.

## Report each record's outcome

| Outcome | What happened |
|---|---|
| `Succeeded` | The handler finished the record. |
| `Rejected` | A check refused it or the handler returned `Skip`. |
| `Failed` | The handler returned `Fail` or another error. |
| `NotAttempted` | The run stopped before this record. |

The summary's title counts the orders that shipped and those that didn't. Its body groups the others by reason, each with up to three orders by their record title and the count of the rest. Past three reasons, it counts the remaining orders without one. Use `success_notification_title` and `failure_notification_title` to name the outcomes. The selection stays available for another operation unless you call `deselect_records_after_completion` as shipping does.

## Run on all or none

Use `ActionDefinition::atomic` to put the writes in one transaction. `PutOnSale` accepts a discount of 5 to 70 percent and writes the reduced price rounded to two decimal places.

::include[../../../rust/examples/shop/docs/actions/src/bulk_actions.rs#actions/bulk-actions/3]{meta='title="src/admin/actions/put_on_sale.rs"'}

An inactive product returns `Fail` and rolls back the price changes. Other handler errors also roll back the transaction. `Skip` still excludes only its own record. A rollback can't retract email or reverse an external payment.

## Handle the selection in one call

Choose `BulkCollectionAction<CustomerResource>` when the handler needs the allowed records together. `EmailCustomers` builds one message addressed to the user and puts the customers on the blind copy list.

::include[../../../rust/examples/shop/docs/actions/src/bulk_actions.rs#actions/bulk-actions/4]{meta='title="src/admin/actions/email_customers.rs"'}

Halogen authorizes each customer before passing `&mut [Customer]` to the handler. Bound the in-memory collection with the table's `max_selectable_records`. The returned `ActionResult` reports how many recipients went into the queued message. Delivery happens later.

## Read the selection from a record action

Use a record action when one row supplies the value to copy. `CopyCategoryToSelected` takes the source category from that row. `access_selected_records` fills `CopyCategoryInput::products` with selected product slugs.

::include[../../../rust/examples/shop/docs/actions/src/bulk_actions.rs#actions/bulk-actions/5]{meta='title="src/admin/actions/copy_category.rs"'}

The server keeps keys within the list scope and selection limit. The handler skips the source product and checks `ProductPolicy::update` for each destination. A page header supplies an empty selection. Use `Table::selectable` if the list has no bulk actions.

## Run on the rows as the user saw them

`requires_version` checks each supplied [record version](../../resources/lifecycle-hooks.md#stale-saves). A changed row gets a rejection while others can proceed. Choose individual rows for this check. An all-matching selection carries no versions, and a missing version gives the server nothing to compare.

## See also

- How-to: [Run long actions in the background](queued-actions.md)
- How-to: [Let users undo](undo.md)
- Reference: [Action definitions and results](reference.md)
- Testing: [Test actions](../testing/actions.md)
