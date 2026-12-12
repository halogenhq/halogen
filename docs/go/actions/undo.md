---
title: Let users undo
description: Restore the form fields an action changed, offer a reversal with its own checks or recover a deleted record from the toast.
type: how-to
related:
  - actions/queued-actions
  - concepts/writes
  - tables/trashed-filter
  - testing/resources
prerequisites:
  - actions/write-an-action
filament: Action
---

A warehouse worker selects the wrong orders and marks them as shipped. Halogen can put the status and shipment time back from the result toast. For work that also changes stock, give the user a separate action that checks stock before reversing the order.

## Make the run undoable

Add `Undoable()` to the [action definition](write-an-action.md). Place this bulk action on the orders resource with `ToolbarActions(action.NewBulkAction(MarkSelectedAsShipped{}))`.

::include[../../../go/examples/shop/docs/actions/undo/admin/ship.go#actions/undo/1]{meta='title="admin/ship.go"'}

`Optimistic` shows the selected rows as shipped while the request runs. The server checks each order and records when it shipped. The result toast stays open with an **Undo** button. Halogen supplies **Done.** if the action has no message of its own.

## Understand which values are restored [#know-what-an-undo-puts-back]

Suppose the worker selects a pending order and a delivered one. Shop ships only the pending order. Undo can return it to pending and clear its shipment time. The delivered order stays out of the offer.

For each changed record the user can still update, Halogen keeps the earlier form values on the server with the version the action left behind. The offer belongs to the user who ran the action. It expires after ten minutes, and closing the toast discards it.

Use this option for record and bulk actions that run during the request. A [queued action](queued-actions.md) runs separately. Files, masked values, columns outside the form and writes to related records need their own reversal.

## Restore the changed fields [#what-the-undo-does]

Choosing **Undo** uses the offer once. Halogen restores the fields through the resource's [update path](../concepts/writes.md) in a transaction. The server checks the update policy, field access and validation again. Hooks and write events still run. The rows change back when the server answers.

| Situation | Result |
|---|---|
| The offer expired, belongs to someone else or has already been used | `404` |
| Someone edited an order after shipment | The later version stays in place. |
| The update policy refuses an order | That order keeps its current values. |
| All orders in the offer were restored | **Undone.** |
| Only some orders were restored | A warning counts orders kept because of later edits and orders refused for other reasons separately. |
| No orders were restored | **Nothing undone.** |

Keep version checks enabled to protect later edits. `WithoutVersionCheck()` removes that protection.

A nested resource's undo URL includes the parent key. For a run from a relation manager, Halogen uses the related resource's form, version and update route. A manager whose related resource is itself nested lacks the parent key for that route and offers no automatic undo.

## Undo with another action

Cancelling a pending order returns its items to stock. By the time the user chooses **Reopen**, someone else may have bought the last unit. Return `Undo[ReopenOrder]()` on the result so the reversal can check stock again.

Enable `DatabaseTransactions()` on the panel to commit the stock and status changes together. Add `action.NewRecordAction(CancelOrder{})` and `action.NewRecordAction(ReopenOrder{})` to the resource's `RecordActions`.

::include[../../../go/examples/shop/docs/actions/undo/admin/cancel.go#actions/undo/2]{meta='title="admin/cancel.go"'}

Halogen looks for the reversal among the record actions and the Edit and View header actions. Choose a record action that takes no input and returns no download. Halogen checks whether the user can run it on the changed order before offering the button, then authorizes the request again. A reversal named on the result takes precedence over `Undoable()`.

## Restore a deleted record

On a resource with [soft deletes](../tables/trashed-filter.md), register `action.NewRestoreAction()` to let a user recover a record from the delete toast. **Restore** appears only when the policy allows it. The toast stays open until the user dismisses it or chooses the action.

A single row's button runs the resource's restore action. A bulk delete offers to restore the permitted records together in one transaction. A delete from a relation manager offers recovery through the related resource.

## Test an undo

Use `halogentest.CallBulkAction` to ship a pending order alongside a delivered one. Verify the stored status before reading `halogentest.UndoURL(t, response)`. Post an empty JSON object to that URL as the same user. Check the **Undone.** toast, both stored statuses and the cleared shipment time. Posting again should give a `404`.

For an explicit reversal, read `halogentest.ToastActionURL(t, response, "reopen-order")`. Check the stock as well as the order after each request.

## See also

- **How-to** [Write an action](write-an-action.md)
- **Explanation** [The life of a write](../concepts/writes.md)
- **Testing** [Test resource pages and writes](../testing/resources.md)
