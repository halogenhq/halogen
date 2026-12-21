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

Show a shipped status while the request runs. Use a fixed patch when every order gets the same value and a record callback when the result depends on the row. Start with a [record action](write-an-action.md) or a [bulk action](bulk-actions.md).

## Patch the row at once

Give `ActionDefinition::optimistic` a `RowPatch<Order>`. `MarkAsShipped` predicts the status and leaves the actual shipment time to the handler.

::include[../../../rust/examples/shop/docs/actions/src/optimistic.rs#actions/optimistic/1]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

`RowPatch::set` checks the value against the column type. The schema carries this fixed patch once. Inertia applies it for the visit and the response replaces it with the stored values. A refusal restores the row and shows the reason.

Lists, relation managers and table widgets have rows to patch. Edit and View headers close the modal and wait for the response to show the result.

## Patch the selected rows

Use the same patch on `MarkSelectedAsShipped`. Its `BulkAction<OrderResource>` implementation still checks `OrderPolicy::ship` and writes one order at a time.

::include[../../../rust/examples/shop/docs/actions/src/optimistic.rs#actions/optimistic/2]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

Only eligible selected rows on the page change. A delivered order stays delivered. Selecting all matches still previews only the rows the browser holds. The response restores any skipped rows and counts them in the toast.

## Patch from the record

`ToggleFeatured` needs the opposite of the product's current flag. Use `optimistic_with` to compute that value for each product and make the same change in `handle`.

::include[../../../rust/examples/shop/docs/actions/src/optimistic.rs#actions/optimistic/3]{meta='title="src/admin/actions/toggle_featured.rs"'}

Only a record action has a single row to read. The record callback enables [version checking](#run-on-the-record-as-the-user-saw-it). If you set both kinds of patch, the last setter supplies the patch.

## Choose an eligible action [#know-when-a-run-cant-be-optimistic]

Both methods require `ActionDefinition<M, ()>`. A modal with input needs to stay open for validation errors. Registration also rejects these combinations.

| Action | Message |
|---|---|
| A bulk action or an action on no record with `optimistic_with` | ``the action `mark-selected-as-shipped` has no one record for `fill_with`, `content`, `modal_heading_with`, `modal_description_with`, `extra_footer_action`, `label_with`, `icon_with`, `color_with`, `badge_with`, `optimistic_with` or `access_selected_records`: only a record action has one`` |
| A queued action | ``the action `mark-selected-as-shipped` runs on the queue, after the request: it can't download a file, show its outcome at once or offer an undo`` |
| A resource's or a user menu's action on no record | ``the action `sync-catalog` runs on no record, so it has no row to show its outcome in at once`` |
| A form action | ``the form action `use-customer-country` has no modal of its own: it runs on the form's state, with a confirmation at most`` |

For a queued run, show [job progress](queued-actions.md#follow-and-cancel-a-run) while the worker handles the records.

## Run on the record as the user saw it

Use `requires_version` when the decision depends on values the user reviewed. This `RefundOrder` demonstrates the confirmation and version check alone. Its handler returns `ActionResult::none()` and issues no refund.

::include[../../../rust/examples/shop/docs/actions/src/optimistic.rs#actions/optimistic/4]{meta='title="src/admin/actions/refund_order.rs"'}

After locking and authorization, the server compares the submitted version before calling the handler. A mismatch leaves the order alone and reports **The order changed since you opened it.**

`optimistic_with` requests the check automatically. Add `requires_version` explicitly for a fixed patch. A bulk run compares the versions of individually selected rows.

[Concurrent-edit protection](../../resources/lifecycle-hooks.md#stale-saves) supplies the token. Requests without a token skip the comparison. A resource with `without_version_check` supplies none.

## Troubleshooting

### The row returns to its earlier value

Check the toast for a refusal. If the action succeeded, compare the patch with the handler and any model hooks that change the saved value.

### A selected row doesn't change

Check `authorize` for that record. A row that can't run the action keeps its original values during the visit.

### A record changed without another browser open

Look for a worker, hook or other application write that changed the version after the page loaded.

## See also

- How-to: [Let users undo](undo.md)
- How-to: [Act on many records](bulk-actions.md)
- Reference: [Action definitions and results](reference.md)
- Explanation: [The life of a write](../concepts/writes.md)
