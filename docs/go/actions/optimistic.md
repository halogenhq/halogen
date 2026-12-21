---
title: Show the outcome at once
description: Show an action's write in its rows while the request runs, for one record or a selection, and reject runs on stale records.
type: how-to
related:
  - actions/undo
  - actions/bulk-actions
  - resources/lifecycle-hooks
  - actions/reference
prerequisites:
  - actions
  - concepts/writes
filament: Action
---

Show an order as shipped in its row while the shipping request runs, and every selected order as shipped while a bulk run writes them. Start with an authorized [record action](write-an-action.md) or [bulk action](bulk-actions.md) whose patch and handler describe the same write.

## Patch the row at once

Give the action's definition `Optimistic`, a function over a probe of the model that returns an `action.RowPatch`. `MarkAsShipped` predicts the status and leaves the shipment time to the handler:

::include[../../../go/examples/shop/docs/actions/optimistic/admin/mark_as_shipped.go#actions/optimistic/1]{meta='title="admin/mark_as_shipped.go"'}

`RowPatch.Set` takes a pointer to a field of the probe and a value of the field's type, so each value matches its column. The patch is the same for every order, so the action's schema carries it once, as `optimistic`. The renderer applies it to the row during an Inertia optimistic visit, then replaces it with the server's answer. A refused run puts the row back and shows the refusal's toast.

Lists, relation managers and table widgets patch their rows. Edit and View headers have no row to patch: their modal closes, and the answer shows the outcome. Match the patch to the handler, so a successful run doesn't replace the prediction with another value.

## Patch the selected rows

A bulk action takes the same setter:

::include[../../../go/examples/shop/docs/actions/optimistic/admin/mark_selected_as_shipped.go#actions/optimistic/2]{meta='title="admin/mark_selected_as_shipped.go"'}

Each selected row on the page whose record allows the action shows the patch. A delivered order, which the policy refuses, keeps its status, as it does in the result. A selection of every matching record patches the rows that the page holds. The server's answer replaces the prediction: a record that the run skipped shows its stored values again, and the result toast counts it.

## Patch from the record

`OptimisticFunc` computes the outcome from the record, such as a flag that the action turns over. Its function receives the record as the row shows it:

::include[../../../go/examples/shop/docs/actions/optimistic/admin/toggle_featured.go#actions/optimistic/3]{meta='title="admin/toggle_featured.go"'}

The page computes the patch for each record that it offers the action on, in the row's action state. Only a record action has one record to read, and the run requires the row's version, as [the version check](#run-on-the-record-as-the-user-saw-it) describes. The two setters replace each other: the last one called decides.

## Choose an eligible action [#know-when-a-run-cant-be-optimistic]

Only an action without input shows its outcome at once: an input modal waits for its validation, so it can't close as the run starts. Registration refuses the other combinations, and each message follows `laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource:`

| Action | Message |
|---|---|
| An action with fields | `its record action 1: the add-note action has fields, whose errors keep its modal open, so it can't show its outcome at once: drop its Optimistic` |
| A bulk action with `OptimisticFunc` | `its toolbar action 1: the bulk action mark-selected-as-shipped runs on the selected records, which have no one row to read a patch from: give it the same patch for every record with Optimistic` |
| A queued action | `its toolbar action 1: the action mark-selected-as-shipped runs on the queue, after the request: it can't download a file, show its outcome at once or offer an undo` |
| A resource's or a user menu's action on no record | `its list's header action 1: the sync-catalog action runs on no record, so it has no row to show its outcome in at once` |
| A form action | `its form: the form's component 1: shipping_country's suffix actions: action 1: the use-customer-country form action patches no row: it runs on the form's state, which its Handle changes, so drop its Optimistic` |

A [queued run](queued-actions.md#follow-and-cancel-a-run) reports its progress apart from the request, so its rows wait for the job.

## Run on the record as the user saw it

`RequiresVersion` runs the action on the values that the user reviewed:

::include[../../../go/examples/shop/docs/actions/optimistic/admin/refund_order.go#actions/optimistic/4]{meta='title="admin/refund_order.go"'}

The trigger submits the record's version. After locking and authorization, the server compares it before it calls the handler. A changed order produces **The order changed since you opened it.** and writes nothing.

- `OptimisticFunc` turns the check on, since its patch reads the row and must not stand for a record that someone else changed.
- `Optimistic` leaves it off, since its patch reads nothing. Add `RequiresVersion` beside it when the decision depends on what the row showed.
- A bulk run compares the version of each row selected on the page.

The version comes from the resource's [concurrent-edit protection](../../resources/lifecycle-hooks.md#stale-saves). A request without one skips the comparison, and a resource with `WithoutVersionCheck` sends none.

## Troubleshooting

### The row returns to its earlier value

Read the result toast first: a refusal restores the rows. If the action succeeded, compare the patch with the handler and the model's hooks, since the server's answer shows the saved value.

### A selected row doesn't change

The row's record doesn't allow the bulk action, so the patch leaves it as the run will. Check the action's `Authorize` for that record.

### A record changed without another browser open

Look for a worker, a hook or another write of the application that changed the version after the page loaded. The version check covers writes beyond the action's own endpoint.

## See also

- How-to: [Let users undo](undo.md)
- How-to: [Act on many records](bulk-actions.md)
- Reference: [Action definitions and results](reference.md)
- Explanation: [The life of a write](../concepts/writes.md)
