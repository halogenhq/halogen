---
title: How a panel handles a request
description: Follow a visit through the panel's middleware, its access ability, the scoped record lookup, the policy and the Inertia props.
type: explanation
related:
  - concepts/type-safety
  - users-and-access
  - users-and-access/authorization
  - concepts/writes
---

A request to `/admin/products/aria-wireless-headphones/edit` has to establish who is asking, which product is reachable and whether editing is permitted. That sequence explains the difference between a login redirect, a missing record and a policy denial.

## Routes and the panel stack

The panel is a Laravel Go package. Its `Register` adds its routes with `Registrar.Bare`, under the panel's path, so they run Halogen's own middleware stack rather than your application's web group. The stack takes the cookies' encryption and the session from your application's web stack, as your `Middleware` option leaves them, then adds `auth.Session` for the panel's user type, the panel's own `inertia.Middleware` with its root view and shared props, the request's toasts and, last, your application's CSRF check, or the framework's `ValidateCSRFToken` when your web stack has none.

On protected routes, the panel checks for a signed-in user, then runs the access ability that `halogen.NewPanel` takes. A guest goes to `{panel}/login`, and the panel keeps the URL of an ordinary `GET` visit so that the login returns there. A request that expects JSON gets `401` instead. A signed-in user whom the ability refuses receives its denial, a `403` with the ability's message unless it chose another status.

The login routes run the opposite check: a signed-in user who opens `{panel}/login` goes to the panel's home. [Decide who may use a panel](../../users-and-access/index.md#panel-access) writes the access ability.

## Tenant and record lookup

A panel with tenants, which `Panel.Tenant[T]()` declares, identifies its tenant before resolving a record. The tenant is the URL's segment after the panel's path, read by the tenant model's route key. A tenant that doesn't exist and one that the user's `HasTenants[T].CanAccessTenant` refuses both return `404`. The tenant goes on the request's context and narrows every query of the resources that it owns.

The handler resolves `aria-wireless-headphones` through the product's route key, its `RouteKeyName`, within the tenant's records and the resource's `QueryFunc` scope. An unknown key and an unreachable record both return `404`. Only a reachable record reaches the policy's `Update` ability for the edit request.

Navigation and buttons reflect earlier server answers. They aren't evidence that a later operation is authorized. A request made directly to the URL still passes the same scope and policy checks.

## Page data and drawing

The handler supplies the record's projected attributes, the resource's schema, what the user may do with the record and the page's header actions, such as **Delete** when the policy's `Delete` ability allows it. The panel's shared props carry its brand name, its navigation, the signed-in user and the catalog of its texts. Navigation lists only the resources whose `ViewAny` ability allows the user.

The first visit returns HTML containing the Inertia page, with a shell that the root view paints before the renderer's bundle runs. Later Inertia visits return page JSON. `Halogen/Resources/Edit` identifies the renderer page that draws the form. The schema describes the controls; the record props carry their values.

```text
route → session, user and Inertia → signed-in user and access ability
      → tenant → scoped record → policy → props → renderer
```

In order: match the route, run the stack, establish access, resolve the tenant and the record, authorize the operation, resolve the props and draw the page. The [schema reference](../../shared/schema.md) describes the payload separately from this server sequence.

## Writes and partial visits

Saving sends `PATCH /admin/products/aria-wireless-headphones`. It repeats the access, record and policy checks before validation and the write. A successful save redirects to the Edit page with a **Product saved** toast. Invalid input returns the form's field errors without a write. A save whose record changed since the page loaded writes nothing and returns to the form with the conflict flash.

A save that fails another way stays on its form with a danger toast: the policy's message for a denial, the catalog's `resources.missing` message for a record that left the scope, and the generic `resources.failed` message for a server error, which the application's error reporting receives. One in an [ended session](../../test-and-deploy/deployment.md#run-one-write-of-a-session-at-a-time) gets a `401`, and its form waits for the user to log in again.

A partial reload asks for named props, and the response carries only those. One that the page sends by itself only reads the session, so its widgets load side by side while [the writes of a session take turns](../../test-and-deploy/deployment.md#run-one-write-of-a-session-at-a-time). A search or a filter that the user picks saves it, as a visit to a page does. The resource's schema is an Inertia `once` prop, keyed by a hash of its content, so the list, Create and Edit pages send it once between them while every request still runs its authorization. The catalog of texts is a `once` prop too.

An Inertia submission whose CSRF token has expired returns to its form with **The page expired, so nothing was saved. Try again.** Any other request keeps the framework's `403`, with the `X-CSRF-Error` header that tells it from a denial. History encryption protects the page data that the browser's history keeps, and logout clears its key.

## Why it works this way

Owning the stack puts the panel's session, Inertia and CSRF handling in a defined order. Registering the panel's routes inside your application's web group would nest a second `inertia.Middleware` inside the first, and the two disagree on the asset version, which answers every Inertia visit with a `409`. The panel reads your session's parts from the web stack that your application configures, so a change you make there, such as an exception to the CSRF check, reaches the panel too. Removing the check from your web stack doesn't remove it from the panel.

Inertia keeps routes and validation on the server while supporting SPA navigation. PHP Filament's Livewire components have a different request model. Halogen reconstructs each decision from the current request and database, which also gives tests a request boundary they can exercise.

Scoping before policy checks avoids revealing whether an unreachable key exists. A denied operation on a reachable record still reports the policy's message.

## See also

- Explanation: [Types, boot checks and request checks](type-safety.md)
- How-to: [Decide who may use a panel](../../users-and-access/index.md#panel-access)
- Reference: [HTTP routes and endpoint behavior](../../shared/routes.md)
- Reference: [Flash data, validation and errors](../../shared/routes.md#flash-and-errors)
