---
title: Show a toast
description: Send request feedback to the next panel page, choose toast placement and configure failed-request messages.
type: how-to
related:
  - notifications/reference
  - actions/results
  - notifications/database
  - notifications/broadcast
prerequisites:
  - concepts/writes
filament: Notification
---

A toast tells the panel user what their request did. Return an action's result, or call a notification's `Send` while the panel serves the request.

[Notification options](reference.md) covers a message's content and its actions. [How a panel handles a request](../concepts/request-lifecycle.md) shows where a panel's request runs your actions and hooks.

## Return feedback from an action

An action's `Handle` returns `action.Success` once its write succeeds. This order action checks the shipping ability before it updates the order:

::include[../../../go/examples/shop/docs/notifications/toasts/admin/mark_as_shipped.go#notifications/toasts/1]{meta='title="admin/mark_as_shipped.go"'}

The title names the shipped order. `action.Danger` gives a danger toast, and `action.Notify` takes a whole `*halogen.Notification`. A resource's create and save toast **Created.** and **Saved.** with no code of yours, in the request's language.

## Send feedback from a hook or handler

Call a notification's `Send` when your code has another message to give. Shop warns the user who saves an active product that has no stock left:

::include[../../../go/examples/shop/docs/notifications/toasts/admin/products.go#notifications/toasts/2]{meta='title="admin/products.go"'}

Pass the function to the products resource's `AfterSave`. The warning shows beside the save's own toast. Each `Send` adds its toast to the request's toasts, which the panel flashes together as the `toasts` array, in the order they were sent, so a later toast keeps the earlier ones.

`Send` checks each action's URL before it adds anything, and returns an error for a URL that a notification may not open. Outside a panel's request, such as in a queued job, no page shows the toast, and `Send` does nothing. Background work delivers through the [database](database.md) or a [broadcast](broadcast.md) instead.

## Place the messages

Set the panel's `NotificationsPosition`:

::include[../../../go/examples/shop/docs/notifications/toasts/admin/panel.go#notifications/toasts/3]{meta='title="admin/panel.go"'}

Choose `schema.NotificationsPositionTopStart`, `TopCenter`, `TopEnd`, `BottomStart`, `BottomCenter` or `BottomEnd`. Toasts show at the bottom end unless set, and start and end follow the writing direction. The alignment applies from the `sm` breakpoint, and the toasts at the bottom leave room for the form's sticky actions.

The toasts' region is labelled **Notifications** in the panel's language. A screen reader announces a danger toast at once, and the other statuses politely.

## Word failed-request messages

Give an HTTP error status its own title and body with the panel's `ErrorNotification`:

::include[../../../go/examples/shop/docs/notifications/toasts/errors/panel.go#notifications/toasts/4]{meta='title="admin/panel.go"'}

This words the `413` toast; it doesn't set the request's limit. A failed save shows the toast and keeps its form and its input, and so does a request that the server refuses before the panel sees it, such as a body over the limit, a method that the route doesn't take or a timeout. Invalid input shows each field's error instead. A policy's denial, or an error of yours with a message for the user such as `web.Errorf(http.StatusConflict, …)`, keeps its words, while a missing record and a server's error take the panel's wording of their status, or else Halogen's. Under `APP_DEBUG`, a server error's toast adds the error's message, which a production toast never shows.

The boot refuses a status that isn't an error's, and `422`, whose fields show their own errors:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel: ErrorNotification(422, …) words no toast: a toast tells of a failed request, other than 422, whose fields show their errors
```

`WithoutErrorNotifications()` turns the panel's handling off: a failed save renders the error page, an expired page answers the framework's `403` with its `X-CSRF-Error` header, and a request that the server refuses before the panel sees it opens Inertia's error dialog.

## Check delivery and follow-up actions

After a write, `halogentest.AssertNotified` checks the flashed toast's status and title. Test the failure paths too: a denied authorization and invalid input. A notification's action that runs a record action posts to the resource's own endpoint, under that endpoint's scope and authorization, so the toast skips none of them.

For a missing toast, check that the response leads to a panel's page. For a notification action that answers `404`, check that the resource lists the action in its `RecordActions` and that the record is in the resource's scope.

## See also

- Reference: [Notification options](reference.md)
- How-to: [Keep database notifications](database.md)
- How-to: [Write an action](../actions/write-an-action.md)
