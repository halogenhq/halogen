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

Report what an action accomplished, send the user to the next task or return a file. A handler returns an `*action.Result`; start with [Write an action](write-an-action.md) for the handler and access checks.

## Pick the kind of result

| Result | User sees |
|---|---|
| `action.Success(title)` | Success toast |
| `action.Danger(title)` | Danger toast |
| `action.Notify(notification)` | Toast preserving its status |
| `action.None()` | No action toast |
| `action.Download(name, write)` | A file |
| `action.Partial(completed, incomplete)` | A warning describing partial work |

Choose a result after the work completes. A success constructor doesn't perform or commit a write. Return an error from `Handle` when the transaction must roll back.

## Write a toast with buttons

Pass a `halogen.Notification` to `action.Notify` when a title alone doesn't explain the outcome. The link to the customer comes from the panel's customers resource, which the action holds:

::include[../../../go/examples/shop/docs/actions/results/admin/cancel_order.go#actions/results/1]{meta='title="admin/cancel_order.go"'}

Notification styling, duration, body formatting and button options belong to [Notification options](../notifications/reference.md). An action result uses the same notification builder as other deliveries.

## Run an action from a toast

Use a notification button that runs the next operation, whose endpoint the resource's `RunURL[A]` gives:

::include[../../../go/examples/shop/docs/actions/results/payments/payments.go#actions/results/2]{meta='title="payments/payments.go"'}

`RunURL` builds the record action's endpoint, and returns an error for an action that collects input, which a toast has no modal for. Following it repeats the action's authorization and rate limit. It doesn't reuse the authority of the code that sent the toast.

## Choose a destination

Call `Redirect(url)` on the result for an Inertia visit. Use `RedirectExternal(url)` for a full page load and `OpenInNewTab` to keep the current page. A URL that isn't relative, nor over the web, mail or the phone, fails the run. Prefer the resource's URL helpers, as [Link to pages and actions](../resources/linking.md) shows, to assembling panel paths.

## Hand the user a file

Call `Downloads` in a record action's definition and return `action.Download`, with the file's name and a function that writes it as it streams:

::include[../../../go/examples/shop/docs/actions/results/admin/download_packing_slip.go#actions/results/3]{meta='title="admin/download_packing_slip.go"'}

The initial action request validates the run and sends the browser to a short-lived, one-time link. Following it runs the handler and streams the file while the page stays, repeating the access checks. The link belongs to the user and resource. Only a record action downloads: a `Download` from an action without `Downloads` fails its run.

Keep generated files on an appropriate disk and apply the retention described in [Store uploads and generated files](../deployment/files.md).

## Report partial work

Represent completed and incomplete external steps explicitly:

::include[../../../go/examples/shop/docs/actions/results/admin/ship_with_carrier.go#actions/results/4]{meta='title="admin/ship_with_carrier.go"'}

The panel shows the result as a warning toast titled **Done in part** that lists both. `Step.Reason` explains an unfinished step. This is useful when an external carrier accepted a shipment but a later operation failed. A warning cannot undo an external request; arrange retries and idempotency in application code.

## Return application data

`Data(value)` adds data beside the result, which the toast, the redirect and the download don't show. `DataValue` reads it as JSON, or returns the error of a value that doesn't encode, which also fails the run. Returning data doesn't change the resource's projection or permit otherwise hidden fields.

## See also

- How-to: [Let users undo](undo.md)
- How-to: [Confirm before running](confirmation.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
