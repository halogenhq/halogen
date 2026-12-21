---
title: Let users undo
description: Restore an action’s changed form fields from its toast, or offer another authorized action that reverses the work.
type: how-to
related:
  - actions/optimistic
  - actions/results
  - resources/soft-deletes
  - testing/actions
prerequisites:
  - actions
  - concepts/writes
filament: Action
---

Offer **Undo** when restoring changed form fields can reverse an [action](write-an-action.md). If the operation adjusts stock or affects another system, define a second action that knows how to reverse that work.

## Make the run undoable

Call `ActionDefinition::undoable` on the shipping action. `MarkSelectedAsShipped` checks each order, saves the status and shipment time and clears the selection.

::include[../../../rust/examples/shop/docs/actions/src/undo.rs#actions/undo/1]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

The [optimistic patch](optimistic.md#patch-the-selected-rows) shows the predicted status during the request. After the write, **Undo** appears after the other toast buttons. If there was no toast, Halogen supplies **Done.**

For a run from a [relation manager](../../resources/relation-managers.md), the related resource owns the offer. Shipping from a customer's Orders tab uses the orders resource's form and update path.

## Understand which values are restored [#know-what-an-undo-puts-back]

Listeners collect changes from `ActionRan` and `BulkActionRan`. For each changed record, the server keeps the earlier form values and the version left by the write. A skipped record contributes nothing. Only the user who ran the action can use the offer. It expires after ten minutes or when the user dismisses the toast.

Files, masked secrets, columns outside the form and changes to related records fall outside this restore. For shipping, include both status and shipment time in the order form if you need both restored.

## Restore the changed fields [#what-the-undo-does]

The server consumes the offer once. It restores eligible values through the resource update path in one transaction. Field access, validation, policies, hooks and write events still apply.

| Condition | Outcome |
|---|---|
| Expired, used or another user's offer | `404` |
| Record changed since the run | Keep its later values. |
| Update denied | Leave the record alone. |
| All records restored | **Undone.** |
| Only some restored | A warning counts changes and refusals. |
| None restored | **Nothing undone.** |

The browser waits for the response because the earlier values live on the server. `without_version_check` removes protection against overwriting later edits.

A nested resource puts Undo under its parent URL. A manager targeting a nested resource lacks that parent URL and offers no Undo. Queued actions and actions without a record reject `undoable`.

## Undo with another action

Use `ActionResult::undo::<A>()` for a reversal with its own rules. `CancelOrder` puts the quantities back in stock. `ReopenOrder` takes them out again and sets the order to pending, even if it was processing before cancellation.

::include[../../../rust/examples/shop/docs/actions/src/undo.rs#actions/undo/2]{meta='title="src/admin/actions/cancel_order.rs"'}

Register the reversal in the row or record header actions. The completed record must allow it for the button to appear. The reversal takes no input and opens no modal or URL. The server checks its access again. Automatic Undo takes precedence if you configure both.

## Restore a deleted record

A [soft delete](../../resources/soft-deletes.md) offers **Restore** when `restore` allows it. The toast stays until dismissed. A row uses `RestoreAction` and a bulk restore runs in one transaction. A manager uses the related resource's restore route.

## Test an undo

Read `undo_url()` from the returned page and post as the original user. Check the saved values and toast. Start an event fake after the original run so the listener can collect changes. For a manager, follow the response from `relation_manager::<R, M>(key)`. See [Test actions](../testing/actions.md).

## See also

- How-to: [Show the outcome at once](optimistic.md)
- How-to: [Delete, trash and restore records](../../resources/soft-deletes.md)
- Reference: [Action definitions and results](reference.md)
- Explanation: [The life of a write](../concepts/writes.md)
