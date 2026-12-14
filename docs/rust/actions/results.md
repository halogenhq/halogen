---
title: Return an action's result
description: Return action toasts, notification buttons, redirects, downloads, partial-work reports and data for API clients.
type: how-to
related:
  - notifications/toasts
  - notifications/database
  - actions/undo
  - actions/reference
prerequisites:
  - actions
filament: Action
---

Return an `ActionResult` from the [handler](write-an-action.md) to tell the user what happened and offer the next step. Propagate a failed write with `?` when the transaction must roll back.

## Pick the kind of result

| Constructor | Use it for |
|---|---|
| `success(title_or_notification)` | A success toast after the work completes. |
| `danger(title_or_notification)` | A danger toast explaining a problem. |
| `notify(notification)` | A toast that keeps the notification's status. |
| `none()` | A run that needs no toast. |
| `download(download)` | A file response. |
| `partial(completed, incomplete)` | A warning listing completed and unfinished steps. |

A result describes the outcome. Returning a danger toast alone doesn't roll back a write.

## Write a toast with buttons

`CancelOrder` saves the cancelled status and builds a URL to the customer's edit page. Pass a persistent `Notification` to `ActionResult::success` so **Open customer** remains available while the user reads the message.

::include[../../../rust/examples/shop/docs/actions/src/results.rs#actions/results/1]{meta='title="src/admin/actions/cancel_order.rs"'}

The example allows the action. Use your cancellation policy in `authorize`. The same [notification options](../notifications/reference.md) control the body, duration and buttons across delivery methods.

## Run an action from a toast

A button can also start another action. The `payment_cleared` function sends a toast directly and offers **Mark as shipped** for the paid order.

::include[../../../rust/examples/shop/docs/actions/src/results.rs#actions/results/2]{meta='title="src/payments.rs"'}

`NotificationAction::run::<OrderResource, MarkAsShipped>` uses the order number to build the action URL. The server checks shipping access when the user presses the button. `close` dismisses the notification.

## Choose a destination

Chain `redirect(url)` for an Inertia visit or `redirect_external(url)` for a full page load. Add `open_in_new_tab()` to keep the original page open. Halogen refuses unsafe schemes.

Build panel destinations with the resource URL helpers. When returning to a list, preserve the originating query so the user keeps their search and filters.

## Hand the user a file

Declare `downloads()` on a record action. `DownloadPackingSlip` loads the order's lines, looks up a SKU for each and returns a `laravel::http::Download` named for the order.

::include[../../../rust/examples/shop/docs/actions/src/results.rs#actions/results/3]{meta='title="src/admin/actions/download_packing_slip.rs"'}

This example builds the text in memory and allows the run. Apply your order policy and use a CSV writer for values that may contain separators, quotes or line breaks.

The first request gets a short-lived link tied to the user and resource. Following it checks access, password confirmation and throttling before the handler runs. Queued actions can't return downloads. For files you retain, choose [storage and expiry](../deployment/files.md).

## Report partial work

When a charge succeeds but the carrier can't print a label, report each step separately. `label_refused` returns a warning and attaches the carrier's reason to the unfinished step.

::include[../../../rust/examples/shop/docs/actions/src/results.rs#actions/results/4]{meta='title="src/admin/actions/ship_with_carrier.rs"'}

A retry should resume with the label. Keep enough state in your application to avoid charging the card twice.

## Return application data

Use `data(value)` to attach serializable data to the outcome. `data_value()` returns JSON or the serialization error. Choose the values you expose explicitly. Attaching data doesn't change which fields the resource projects.

## See also

- How-to: [Let users undo](undo.md)
- Reference: [Action definitions and results](reference.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test actions](../testing/actions.md)
