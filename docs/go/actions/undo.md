---
title: Let users undo
description: Restore the form fields an action changed, offer a reversal with its own checks or recover a deleted record from the toast.
type: how-to
related:
  - actions/queued-actions
  - concepts/writes
  - resources/soft-deletes
  - testing/resources
prerequisites:
  - actions/write-an-action
filament: Action
---

A warehouse worker selects the wrong orders and marks them shipped. Halogen puts the status and the shipment time back from the result toast. For work that also changes stock, give the user a second action that checks stock before it reverses the order.

## Make the run undoable

Add `Undoable` to the [action's definition](write-an-action.md). List this bulk action on the orders resource with `ToolbarActions(action.NewBulkAction(MarkSelectedAsShipped{}))`:

::include[../../../go/examples/shop/docs/actions/undo/admin/ship.go#actions/undo/1]{meta='title="admin/ship.go"'}

The [optimistic patch](optimistic.md#patch-the-selected-rows) shows the selected rows as shipped while the request runs. The server checks each order and records when it shipped. The result toast stays open with an **Undo** button after its other buttons, and Halogen supplies **Done.** when the action gives no toast of its own.

## Understand which values are restored [#know-what-an-undo-puts-back]

Suppose the worker selects a pending order and a delivered one. Shop ships only the pending order, so Undo returns it to pending and clears its shipment time, and the delivered order stays out of the offer.

For each changed record that the user may still update, Halogen keeps the earlier form values on the server, with the version that the action left behind. The offer belongs to the user who ran the action. It expires after ten minutes, and closing the toast discards it.

- Files, masked values, columns outside the form and writes to related records need a reversal of their own.
- Include both the status and the shipment time in the order's form when both must come back.

## Restore the changed fields [#what-the-undo-does]

Choosing **Undo** uses the offer once. Halogen restores the fields through the resource's [update path](../concepts/writes.md) in one transaction. The server checks the update policy, field access and validation again, and hooks and write events run. The rows change back when the server answers.

| Situation | Result |
|---|---|
| The offer expired, belongs to someone else or was already used | `404` |
| Someone edited an order after the run | The later version stays. |
| The update policy refuses an order | That order keeps its values. |
| Every order in the offer was restored | **Undone.** |
| Some orders were restored | A warning that counts the orders kept for later edits and those refused for other reasons |
| No order was restored | **Nothing undone.** |

Keep the version check on to protect later edits. `WithoutVersionCheck` removes that protection.

- A nested resource's undo URL includes the parent's key.
- A run from a [relation manager](../../resources/relation-managers.md) uses the related resource's form, version and update route. A manager whose related resource is itself nested lacks the parent key for that route, and offers no undo.
- A [queued action](queued-actions.md#know-what-a-queued-action-cant-do) and an action on no record refuse `Undoable` at boot.

## Undo with another action

Cancelling a pending order returns its items to stock. By the time the user chooses **Reopen**, someone else may have bought the last unit. Return `Undo[ReopenOrder]()` on the result, so the reversal checks stock again.

Set `DatabaseTransactions` on the panel to commit the stock and status changes together. List `action.NewRecordAction(CancelOrder{})` and `action.NewRecordAction(ReopenOrder{})` in the resource's `RecordActions`:

::include[../../../go/examples/shop/docs/actions/undo/admin/cancel.go#actions/undo/2]{meta='title="admin/cancel.go"'}

- Halogen looks for the reversal among the record actions and the Edit and View header actions.
- The reversal is a record action that takes no input and returns no download.
- Halogen checks that the user may run it on the changed order before it offers the button, and authorizes the request again.
- A reversal named on the result takes precedence over `Undoable`.

## Restore a deleted record

On a resource with [soft deletes](../../resources/soft-deletes.md), list `action.NewRestoreAction()` so the delete toast offers **Restore**. The button shows only when the policy allows a restore, and the toast stays open until the user dismisses it or chooses the button.

A single row's button runs the resource's restore action. A bulk delete offers to restore the permitted records together, in one transaction. A delete from a relation manager offers recovery through the related resource. The [trashed filter](../../resources/soft-deletes.md#trashed-filter) lists the records to restore later.

## Test an undo

Ship a pending order beside a delivered one with `halogentest.CallBulkAction`, and check the stored status. Read `halogentest.UndoURL(t, response)` and post an empty JSON object to it as the same user. Check the **Undone.** toast, both stored statuses and the cleared shipment time. A second post answers `404`.

For an explicit reversal, read `halogentest.ToastActionURL(t, response, "reopen-order")`, and check the stock as well as the order after each request. [Test actions](../testing/actions.md#undo-a-run) covers both.

## See also

- How-to: [Show the outcome at once](optimistic.md)
- How-to: [Delete, trash and restore records](../../resources/soft-deletes.md)
- Reference: [Action definitions and results](reference.md)
- Explanation: [The life of a write](../concepts/writes.md)
