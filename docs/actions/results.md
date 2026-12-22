---
title: Results
description: Report an outcome, offer a file or another action, predict row changes and let the user undo a write.
type: how-to
related:
  - actions
  - actions/bulk-actions
  - panels/notifications
  - resources/lifecycle-hooks
  - test-and-deploy/test-actions
prerequisites:
  - actions
filament: Action
api:
  rust: halogen::action::ActionResult
  go: halogenhq.dev/halogen/action.Result
---

Return a result from the handler to tell staff which order they cancelled and offer the customer's page.

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results/1]{meta='title="src/admin/actions/cancel_order.rs"'}

::include[../../go/examples/shop/docs/actions/results/admin/cancel_order.go#actions/results/1]{meta='title="admin/cancel_order.go"'}

## Options

A danger toast alone doesn't roll back a write. Return an error when the transaction must roll back.

| Option | Rust | Go | Does |
|---|---|---|---|
| Status | `success`, `danger` | `action.Success`, `action.Danger` | Shows a success or danger toast. |
| Notification | `notify` | `action.Notify` | Keeps the [notification's](../panels/notifications.md#options) status and buttons. |
| Silent result | `none` | `action.None` | Omits the toast. |
| Navigation | `redirect`, `redirect_external` | `Redirect`, `RedirectExternal` | Starts an Inertia visit or a full page load. |
| Separate tab | `open_in_new_tab` | `OpenInNewTab` | Keeps the original page open. |
| File | `download` | `action.Download` | Streams a download. |
| Partial work | `partial`, `is_partial` | `action.Partial`, `IsPartial` | Reports or detects unfinished steps. |
| Data | `data`, `data_value` | `Data`, `DataValue` | Attaches application data or reads its JSON. |
| Reversal | `undo` | `Undo` | Offers another action by type. |

Build destinations with [resource URLs](../resources/labels-and-urls.md). Halogen rejects unsafe schemes. Data doesn't appear in the toast. Choose what to expose and propagate any serialization error.

## Run an action from a toast

After payment, offer **Mark as shipped**. Use :rust[`NotificationAction::run`]:go[the resource's `RunURL` and the button's `RunURL`] for an action without input. The server checks authorization and rate limits when the user clicks. :rust[`close`]:go[`Close`] dismisses the toast.

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results/2]{meta='title="src/payments.rs"'}

::include[../../go/examples/shop/docs/actions/results/payments/payments.go#actions/results/2]{meta='title="payments/payments.go"'}

## Download a file

Declare :rust[`downloads`]:go[`Downloads`] on a record action. The request validates the input and gives the user a short-lived, single-use link. Following it checks access again, runs the handler and streams the packing slip. Queued actions can't download.

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results/3]{meta='title="src/admin/actions/download_packing_slip.rs"'}

::include[../../go/examples/shop/docs/actions/results/admin/download_packing_slip.go#actions/results/3]{meta='title="admin/download_packing_slip.go"'}

## Report partial work

If the charge succeeds but the carrier refuses a label, list the completed and unfinished steps separately. Use :rust[`ActionStep::new` and `reason`]:go[`action.NewStep` and `Reason`] to explain the failure. Save enough information to retry the label without charging twice.

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results/4]{meta='title="src/admin/actions/ship_with_carrier.rs"'}

::include[../../go/examples/shop/docs/actions/results/admin/ship_with_carrier.go#actions/results/4]{meta='title="admin/ship_with_carrier.go"'}

## Optimistic results [#optimistic]

Predict a row change while the request runs. Choose a record or bulk action with no input that finishes during the request. Lists, relation managers and table widgets can patch rows. A record header has no row to patch.

| Option | Rust | Go | Does |
|---|---|---|---|
| Fixed patch | `optimistic` | `Optimistic` | Sets the same values on eligible rows. |
| Computed patch | `optimistic_with` | `OptimisticFunc` | Reads one record and requests a version check. |
| Version check | `requires_version` | `RequiresVersion` | Rejects a changed record when a version accompanies the request. |
| Automatic reversal | `undoable` | `Undoable` | Offers to restore earlier form values. |

Use :rust[`RowPatch::new().set` with a typed column]:go[`action.NewRowPatch().Set` with a field pointer] to predict the status. Leave the shipment time to the server.

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results/optimistic-1]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/actions/results/optimistic/mark_as_shipped.go#actions/results/optimistic-1]{meta='title="admin/mark_as_shipped.go"'}

For a selection, only eligible rows on the page change. The response replaces the prediction with stored values, including any rows the server skipped or refused.

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results/optimistic-2]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/actions/results/optimistic/mark_selected_as_shipped.go#actions/results/optimistic-2]{meta='title="admin/mark_selected_as_shipped.go"'}

Compute a toggle from the row's current value. The last patch setter wins.

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results/optimistic-3]{meta='title="src/admin/actions/toggle_featured.rs"'}

::include[../../go/examples/shop/docs/actions/results/optimistic/toggle_featured.go#actions/results/optimistic-3]{meta='title="admin/toggle_featured.go"'}

A fixed patch doesn't request a version check. Add one separately when the decision depends on the values the user reviewed. This refund definition shows the check alone.

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results/optimistic-4]{meta='title="src/admin/actions/refund_order.rs"'}

::include[../../go/examples/shop/docs/actions/results/optimistic/refund_order.go#actions/results/optimistic-4]{meta='title="admin/refund_order.go"'}

## Undo

Offer **Undo** when a record or bulk action changes form fields. Include both status and shipment time in the form to restore both.

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results/undo-1]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/actions/results/undo/ship.go#actions/results/undo-1]{meta='title="admin/ship.go"'}

The offer belongs to the user who ran the action. It works once, until the toast closes or ten minutes pass. If an error rolls the restore back, the user can try again within those ten minutes. An expired or reused offer returns `404`, as does an offer for another user. Halogen checks update access, field rules and the version left by the action. It restores eligible values in one transaction and reports skipped records. Disabling [version checks](../resources/lifecycle-hooks.md) with :rust[`without_version_check`]:go[`WithoutVersionCheck`] removes protection against later edits.

### Reverse related writes

Files, masked values, fields outside the form and changes to related records need their own reversal. Register both actions and enable :rust[`database_transactions`]:go[`DatabaseTransactions`] on the panel so stock and status change together. **Reopen** checks available stock before taking the items back out.

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results/undo-2]{meta='title="src/admin/actions/cancel_order.rs"'}

::include[../../go/examples/shop/docs/actions/results/undo/cancel.go#actions/results/undo-2]{meta='title="admin/cancel.go"'}

An explicit reversal takes precedence over automatic Undo. Choose a record action without input or a download. Halogen checks access before offering it and again when it runs.

### Restore a deleted record

For [soft deletes](../resources/soft-deletes.md), list :rust[`RestoreAction`]:go[`action.NewRestoreAction`] so authorized users can restore a deleted record from the toast. A bulk restore handles the permitted records together.

<details>
<summary>Undo from a relation manager</summary>

The manager uses the related resource's update route. A nested resource needs its parent key, so a manager without that key can't offer Undo.

</details>
