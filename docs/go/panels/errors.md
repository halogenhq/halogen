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

Give users a useful failure message while preserving their form input. Start with [How a panel handles a request](../concepts/request-lifecycle.md) so page visits, writes and JSON requests remain distinct.

## Choose feedback for a failed status

Set a status-specific toast with the panel's `ErrorNotification`:

::include[../../../go/examples/shop/docs/panels/errors/admin/panel.go#panels/errors/1]{meta='title="admin/panel.go"'}

The status is an HTTP status code, such as `http.StatusRequestEntityTooLarge` from `net/http`. The panel words the toast of a save that fails on a missing record (`404`) or a server error, and the renderer words the toast of a request that the server refused before the panel saw it: `405`, `413`, `423` and `503`. The page stays, with what the user entered. Field validation keeps its `422` errors beside the fields. Wording `422`, or a status that isn't an error's, fails the panel's boot check, and the application doesn't start:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel: ErrorNotification(422, …) words no toast: a toast tells of a failed request, other than 422, whose fields show their errors
```

A policy denial's message, or one written for the user with `web.Errorf`, such as a hook's `409`, takes precedence over generic wording. The panel reads it with Laravel for Go's `web.PublicMessage`, so a hook that wraps the error with `fmt.Errorf` for the log shows the user its message alone, as an action's toast, a queued run's outcome, a failed import row and the [HTTP API](../integrations/http-api.md)'s problem details do. Without a wording of its own, a save whose record is gone shows the catalog's `resources.missing` message, and a server error its `resources.failed` message, a generic save failure. The panel reports a server error with Laravel for Go's `Request.Report`, which logs it. Under `APP_DEBUG`, its toast's body is the error's message, which can name a table, a query or a value, so production never shows it.

## Preserve input after a failure

Validation failures retain input and mark fields. Other failed saves go back to their page with a danger toast, so the form keeps its input. An Inertia visit whose CSRF token expired stays on its form with **The page expired, so nothing was saved. Try again.** Any other request, a Precognition request among them, keeps Laravel for Go's `403` with its `X-CSRF-Error: token-mismatch` header.

An `ErrorNotification` for `403` doesn't replace the expiry message.

A save in an [ended session](../deployment/deployment.md#run-one-write-of-a-session-at-a-time) gets a `401` and writes nothing. Its form stays under a toast whose **Log in** opens the login in another tab, and the same form saves once the user is logged in there.

## Customize failed visits

A user whom the panel admits sees an error within the panel shell. A missing or out-of-scope record returns `404`; a policy refusal returns `403`. The page offers a back link when history allows it and a home link.

Guests and users denied entry receive a standalone error page. Override fallback messages with the panel's `Translations`, where `en` rewords the English messages:

::include[../../../go/examples/shop/docs/panels/errors/catalog/panel.go#panels/errors/3]{meta='title="admin/panel.go"'}

A key that the catalog leaves out keeps its message. A key that Halogen has no message for, as a misspelt one is, fails the boot check. A denial's own message still takes precedence. [The catalog](../../shared/catalog.md#key-groups) names the `errors` keys.

## Delegate error handling

`WithoutErrorNotifications` lets failed writes render the error page and requests that the server refused before the panel saw them open Inertia's error dialog. A write that the CSRF check refuses keeps Laravel for Go's `403` with its `X-CSRF-Error` header, and the toast of an ended session stays. Choose it when your frontend implements the corresponding feedback.

## See also

- Reference: [Flash data, validation and errors](../../shared/flash-and-errors.md)
- Reference: [Message catalog and translation keys](../../shared/catalog.md)
- How-to: [Brand a panel](branding.md)
- Testing: [Test forms](../testing/forms.md)
