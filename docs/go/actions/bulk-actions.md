---
title: Act on many records
description: Ship orders independently, discount products in one transaction or send one notice to a selection of customers.
type: how-to
related:
  - actions/write-an-action
  - actions/queued-actions
  - actions/confirmation
  - testing/authorization
prerequisites:
  - concepts/writes
filament: BulkAction
---

Let staff select orders across pages and mark them shipped in one submission. An order that someone else has cancelled stays closed while the rest go out.

## Write a bulk action

Implement [`action.Bulk`](https://pkg.go.dev/halogenhq.dev/halogen/action#Bulk) for work that runs on each record independently. Halogen validates the input once. Each call to `Handle` receives that input and one order, so the row action's shipping function serves both:

::include[../../../go/examples/shop/admin/mark_as_shipped.go#actions/bulk-actions/1]{meta='title="admin/mark_as_shipped.go"'}

Add the action to the orders table with [`ToolbarActions`](https://pkg.go.dev/halogenhq.dev/halogen#Resource.ToolbarActions). The list offers checkboxes, and shows the available actions once the user selects rows:

::include[../../../go/examples/shop/admin/orders.go#actions/bulk-actions/2]{meta='title="admin/orders.go"'}

`laravel make:halogen-action MarkAsShipped --model Order --bulk` writes a bulk action and its test.

## Check and write each record [#how-a-bulk-run-goes]

The user picks individual orders, or selects every match and excludes a few. For every match, Halogen rebuilds the scoped query with the active tab, search and filters. The table's `MaxSelectableRecords` caps a selection, 1,000 unless set.

For each route key, the server reads the order in scope and checks visibility, the disabled state and `Authorize`. With `DatabaseTransactions` on, each order runs in its own transaction: Halogen locks the order and checks access again inside it. A refusal leaves the order untouched, and the run goes on.

A run in the request starts no order after 20 seconds, and the orders it hasn't reached by then count as not attempted. [Queue the action](queued-actions.md) when the selection can take longer.

## Report each record's outcome

Return `nil` after shipping. When an order can't ship, return the outcome that says why.

| Outcome | What happened |
|---|---|
| Succeeded | The handler completed. |
| Rejected | A check refused the record, or the handler returned `action.Skip`. |
| Failed | The handler returned `action.Fail` or another error. |
| Not attempted | The run stopped before it reached the record, or rolled back its work. |

The toast's title counts the orders that shipped and those that didn't. Its body groups the others by reason, each with up to three orders by their record title and the count of the rest. Past three reasons, it counts the remaining orders without one.

- `SuccessNotificationTitle` and `FailureNotificationTitle` replace the title's count.
- The panel's `Translations` change the default titles, `bulk_actions.ran` and `bulk_actions.ran_and_skipped`, which name the action by its `Label`.
- `DeselectRecordsAfterCompletion` clears the checkboxes after the run.

In a test, submit an open order and a cancelled one with `halogentest.CallBulkAction`. Check with `halogentest.AssertNotification` that the toast names the cancelled order and why it stayed, then read both orders: only the open one shipped.

## Run on all or none

List `action.NewBulkAction(PutOnSale{})` on the products table. [`Atomic`](https://pkg.go.dev/halogenhq.dev/halogen/action#Definition.Atomic) rolls back the discount when any product that the handler receives has left the store:

::include[../../../go/examples/shop/docs/actions/bulk-actions/admin/put_on_sale.go#actions/bulk-actions/3]{meta='title="admin/put_on_sale.go"'}

The products run in one transaction, each with a savepoint. A rejection or `action.Skip` leaves that product unchanged, and the sale goes on. `action.Fail` for an inactive product rolls back the whole sale: that product failed, and the other products that no check rejected count as not attempted. A rollback can't recall mail or reverse a payment.

## Handle the selection in one call

To send one message to many customers, list `action.NewBulkCollectionAction(EmailCustomers{})`. The [collection handler](https://pkg.go.dev/halogenhq.dev/halogen/action#BulkCollection) receives a slice of the customers that `Authorize` allows, and returns one result. The message goes to the operator, with the customers as blind copies, which keeps their addresses private:

::include[../../../go/examples/shop/docs/actions/bulk-actions/admin/email_customers.go#actions/bulk-actions/4]{meta='title="admin/email_customers.go"'}

The panel checks each customer before it passes the slice to `Handle`. Set `MaxSelectableRecords` to a count that fits in memory. The example queues the mail, and the action itself runs in the request.

## Read the selection from a record action

Put `action.NewRecordAction(CopyCategoryToSelected{})` on the source product's row. [`AccessSelectedRecords`](https://pkg.go.dev/halogenhq.dev/halogen/action#Definition.AccessSelectedRecords) fills a field of the input with the selected route keys. Products route by slug, so the field holds strings:

::include[../../../go/examples/shop/docs/actions/bulk-actions/admin/copy_category.go#actions/bulk-actions/5]{meta='title="admin/copy_category.go"'}

`Authorize` checks the source product. Resolve the destination keys through a query that the user may read, and check the update ability of each destination before you copy the category.

## Run on the rows as the user saw them

`RequiresVersion` on the definition runs a versioned resource's action on each [record version](../../resources/lifecycle-hooks.md#stale-saves) that the page showed. Halogen compares each version with the stored record before it writes. A changed order keeps its values and gets a rejection of its own, while the others proceed.

A selection of every matching record carries no versions, so the run refuses it with **Select the records on this page: this action runs on the records as you saw them.** Test a changed order beside one that the team can still ship.

## See also

- How-to: [Run long actions in the background](queued-actions.md)
- How-to: [Let users undo](undo.md)
- Reference: [Action definitions and results](reference.md)
- Testing: [Test actions](../testing/actions.md)
