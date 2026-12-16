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

Let staff select orders across pages and mark them shipped in one submission. An order that someone else has cancelled should stay closed while the rest go out.

## Write a bulk action

Implement [action.Bulk](https://pkg.go.dev/halogenhq.dev/halogen/action#Bulk) for work that can run independently on each record. Halogen validates the input once. Each call to `Handle` receives that input and one order, so you can reuse the row action's shipping function.

::include[../../../go/examples/shop/admin/mark_as_shipped.go#actions/bulk-actions/1]{meta='title="admin/mark_as_shipped.go"'}

Add the action to the orders table with [ToolbarActions](https://pkg.go.dev/halogenhq.dev/halogen#Resource.ToolbarActions). The list offers checkboxes and shows the available actions when the user selects rows.

::include[../../../go/examples/shop/admin/orders.go#actions/bulk-actions/2]{meta='title="admin/orders.go"'}

## Check and write each record [#how-a-bulk-run-goes]

The user can pick individual orders or select all matches and exclude a few. For all matches, Halogen rebuilds the scoped query with the active tab, search and filters. The table's `MaxSelectableRecords` defaults to 1,000.

For each route key, the server reads the order in scope and checks visibility, the disabled state and `Authorize`. With `DatabaseTransactions` enabled, Halogen locks the order and checks access inside that order's transaction. A refusal leaves it untouched and the run continues.

Halogen checks a 20-second request budget between records. [Queue long runs](queued-actions.md) when the work might take longer.

## Report each record's outcome

Return `nil` after shipping. When an order can't ship, choose the outcome that explains why.

| Outcome | What happened |
|---|---|
| Succeeded | The handler completed. |
| Rejected | A check refused the record or the handler returned `action.Skip`. |
| Failed | The handler returned `action.Fail` or another error. |
| Not attempted | The run stopped before reaching the record or rolled back its work. |

The toast's title counts the orders that shipped and those that didn't. Its body groups the others by reason, each with up to three orders by their record title and the count of the rest. Past three reasons, it counts the remaining orders without one. Set the action's `Label` and use the panel's `Translations` for the summary headings `bulk_actions.ran` and `bulk_actions.ran_and_skipped`. `DeselectRecordsAfterCompletion` clears the checkboxes.

In a test, submit an open order and a cancelled order with `halogentest.CallBulkAction`. Check with `halogentest.AssertNotification` that the toast names the cancelled order and why it stayed, then read both orders. Only the open order should ship.

## Run on all or none

Register `action.NewBulkAction(PutOnSale{})` on the products table. Use [Atomic](https://pkg.go.dev/halogenhq.dev/halogen/action#Definition.Atomic) to roll back the discount if any product the handler receives has left the store.

::include[../../../go/examples/shop/docs/actions/bulk-actions/admin/put_on_sale.go#actions/bulk-actions/3]{meta='title="admin/put_on_sale.go"'}

Each product has a savepoint in one transaction. A rejection or `action.Skip` leaves that product unchanged and lets the sale continue. Returning `action.Fail` for an inactive product rolls back the entire sale. That product failed and the other unrejected products count as `notAttempted`. Database rollback can't recall mail or reverse a payment.

## Handle the selection in one call

To send one message to many customers, register `action.NewBulkCollectionAction(EmailCustomers{})`. The [collection handler](https://pkg.go.dev/halogenhq.dev/halogen/action#BulkCollection) receives a slice of authorized customers and returns one result. Send the message to the operator with blind copies to keep customer addresses private.

::include[../../../go/examples/shop/docs/actions/bulk-actions/admin/email_customers.go#actions/bulk-actions/4]{meta='title="admin/email_customers.go"'}

The panel checks each customer before passing the slice to `Handle`. Choose a selection limit that lets you hold the entire slice in memory. The example queues the mail and runs the action in the request.

## Read the selection from a record action

Put `action.NewRecordAction(CopyCategoryToSelected{})` on the source product's row. Use [AccessSelectedRecords](https://pkg.go.dev/halogenhq.dev/halogen/action#Definition.AccessSelectedRecords) to receive the selected route keys in the input. Products use slugs, so the field holds strings.

::include[../../../go/examples/shop/docs/actions/bulk-actions/admin/copy_category.go#actions/bulk-actions/5]{meta='title="admin/copy_category.go"'}

`Authorize` checks the source product. Resolve the destination keys through a query the user may access and check permission to update each destination before copying the category.

## Run on the rows as the user saw them

Use `RequiresVersion` on the definition for a versioned resource. Halogen compares each supplied version with the record before writing. A stale order keeps its values and gets its own outcome. Include a stale order in your test alongside one the team can still ship.

## See also

- How-to: [Run long actions in the background](queued-actions.md)
- How-to: [Test authorization](../testing/authorization.md)
- Explanation: [The life of a write](../concepts/writes.md)
