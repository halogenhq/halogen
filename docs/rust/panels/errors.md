---
title: "Customize failed-request feedback"
description: Keep failed writes on their forms and customize the feedback for failed requests and visits.
type: how-to
related:
  - notifications/toasts
  - forms/drafts-and-autosave
  - panels/languages
  - resources/labels-and-urls
  - panels/clusters
prerequisites:
  - panels
filament: Error notifications
---

When a save fails, keep the form open and tell the user what to change. A failed [page visit](../concepts/request-lifecycle.md) needs a way back instead.

## Choose feedback for a failed status

Shop gives a `413` response the title **Too large to save** and asks the user to resize the photo. Import `StatusCode` from `laravel::http` and pass the status, title and body to `Panel::error_notification`.

::include[../../../rust/examples/shop/docs/panels/src/errors.rs#panels/errors/1]{meta='title="src/admin/mod.rs"'}

This changes the message only. Match the 8 MB advice to the limits your application enforces. The toast also covers requests the server rejects before the handler runs, including `405`, `413` and `503`.

Only error statuses qualify. Halogen reserves `422` for field errors. Trying to give it a toast fails boot.

```text
`error_notification(422 Unprocessable Entity, ..)` words no toast: a toast tells of a failed request, other than `422`, whose fields show their errors
```

A policy denial or `abort_with` can supply a message for the user. The toast shows it as Laravel's `errors::public_message` gives it, without the context that `.context(..)` adds for the log, and so do an action's toast, a bulk or queued run's reasons, a failed import row, the HTTP API and the MCP server. Production hides server error details behind a generic save failure. Debug mode includes the error and its source location.

## Preserve input after a failure

Validation leaves the input in place and marks the fields that need attention. Other failed saves show a danger toast. An Inertia form whose CSRF token expired stays open with **The page expired, so nothing was saved. Try again.** A general `403` override leaves that message intact.

A save in an [ended session](../deployment/deployment.md#run-one-write-of-a-session-at-a-time) writes nothing and leaves the form as it is. The toast's **Log in** opens the login in another tab, and the form saves once the user is logged in there.

JSON and Precognition requests retain the framework's `403` response and `X-CSRF-Error: token-mismatch` header. For recovery after a network interruption, configure [drafts and autosave](../../forms/drafts-and-autosave.md).

## Customize failed visits

Users who can enter the panel see an error page with navigation, a home link and a back link when history permits. A missing or out-of-scope record returns `404`. A policy denial returns `403`. An expired generated download returns `410`.

Guests and users denied panel access see a standalone page. To suggest whom to contact, override `errors.descriptions.forbidden` in the English catalog on the panel builder.

::include[../../../rust/examples/shop/docs/panels/src/errors.rs#panels/errors/3]{meta='title="src/admin/mod.rs"'}

The description applies when the denial supplies no message. The [catalog reference](../../shared/catalog.md) lists the other error keys.

## Delegate error handling

Call `Panel::without_error_notifications` when your frontend supplies its own feedback. Failed writes can then render error pages, and failures before the handler can open Inertia's error dialog. CSRF failures retain the framework response. The toast of an ended session stays, since the form's next save depends on it.

Configure [breadcrumbs](breadcrumbs.md) separately to change the trail on error pages.

## See also

- **How-to** [Translate a panel](languages.md)
- **How-to** [Send toasts](../notifications/toasts.md)
- **Testing** [Test forms](../testing/forms.md)
