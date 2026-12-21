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

Return an `*action.Result` from the [handler](write-an-action.md) to tell the user what happened and offer the next step. Return an error from `Handle` when the transaction must roll back.

## Pick the kind of result

| Result | User sees |
|---|---|
| `action.Success(title)` | A success toast |
| `action.Danger(title)` | A danger toast |
| `action.Notify(notification)` | A toast that keeps the notification's status |
| `action.None()` | No toast |
| `action.Download(name, write)` | A file |
| `action.Partial(completed, incomplete)` | A warning that lists completed and unfinished steps |

Choose a result after the work completes. A result describes the outcome: a success constructor doesn't perform or commit a write, and a danger toast alone doesn't roll one back.

## Write a toast with buttons

Pass a `halogen.Notification` to `action.Notify` when a title alone doesn't explain the outcome. The link to the customer comes from the panel's customers resource, which the action holds:

::include[../../../go/examples/shop/docs/actions/results/admin/cancel_order.go#actions/results/1]{meta='title="admin/cancel_order.go"'}

[Notification options](../notifications/reference.md) cover the styling, duration, body and buttons. An action's result uses the same notification builder as the other deliveries.

## Run an action from a toast

A notification button can run the next operation, at the endpoint that the resource's `RunURL[A]` gives:

::include[../../../go/examples/shop/docs/actions/results/payments/payments.go#actions/results/2]{meta='title="payments/payments.go"'}

`RunURL` builds the record action's endpoint. It returns an error for an action that collects input, since a toast has no modal. Following the link repeats the action's authorization and rate limit: it doesn't reuse the authority of the code that sent the toast.

## Choose a destination

Call `Redirect(url)` on the result for an Inertia visit, and `RedirectExternal(url)` for a full page load. `OpenInNewTab` keeps the current page open. A URL that is neither relative nor over the web, mail or the phone fails the run. Build panel destinations with the resource's URL helpers, as [Link to pages and actions](../../resources/labels-and-urls.md#linking) shows.

## Hand the user a file

Call `Downloads` in a record action's definition and return `action.Download`, with the file's name and a function that writes it as it streams:

::include[../../../go/examples/shop/docs/actions/results/admin/download_packing_slip.go#actions/results/3]{meta='title="admin/download_packing_slip.go"'}

The action's request validates the run and sends the browser to a short-lived, one-time link, which belongs to the user and the resource. Following it repeats the access checks, runs the handler and streams the file while the page stays.

- Only a record action downloads. A `Download` from an action without `Downloads` fails its run.
- A queued action can't download, as [Run long actions in the background](queued-actions.md#know-what-a-queued-action-cant-do) shows.
- Keep generated files on a disk with the retention that [Store uploads and generated files](../deployment/files.md) describes.

## Report partial work

Name the completed and the unfinished steps of an external operation:

::include[../../../go/examples/shop/docs/actions/results/admin/ship_with_carrier.go#actions/results/4]{meta='title="admin/ship_with_carrier.go"'}

The panel shows the result as a warning toast titled **Done in part** that lists both. `Step.Reason` explains an unfinished step, such as a label that the carrier refused after the charge went through. A warning can't undo an external request: keep enough state in the application to retry without charging the card twice.

## Return application data

`Data(value)` adds data beside the result, which the toast, the redirect and the download don't show. `DataValue` reads it as JSON, or returns the error of a value that doesn't encode, which also fails the run. Data doesn't change the resource's projection or reveal a hidden field.

## See also

- How-to: [Let users undo](undo.md)
- Reference: [Action definitions and results](reference.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test actions](../testing/actions.md)
