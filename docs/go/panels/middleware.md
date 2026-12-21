---
title: "Add panel middleware"
description: Add middleware at the panel, authenticated-user or tenant boundary without duplicating the panel's request stack.
type: how-to
related:
  - concepts/request-lifecycle
  - deployment/csp
  - deployment/files
  - concepts/writes
  - users-and-access/tenancy
prerequisites:
  - concepts/request-lifecycle
filament: Middleware
---

Run application checks at the point where their required request context exists. Start with the [request lifecycle](../concepts/request-lifecycle.md); the panel supplies sessions, Inertia and CSRF handling itself.

## Define request middleware

A middleware is a `web.Middleware`, a type with a `Handle` method, kept in the package of the feature it serves, as Laravel Go's [middleware guide](https://laravel.com/go/docs/0.x/middleware#middleware-and-responses) has it. This one measures the time spent in the rest of the request:

::include[../../../go/examples/shop/docs/panels/middleware/metrics/timing.go#panels/middleware/1]{meta='title="metrics/timing.go"'}

## Register the middleware

Attach it to the panel with `Middleware`:

::include[../../../go/examples/shop/docs/panels/middleware/admin/panel.go#panels/middleware/2]{meta='title="admin/panel.go"'}

The panel runs this middleware on account pages, the login page among them, as well as on resource and page requests. It runs inside the panel's Content Security Policy, session, `auth.Session`, locale, Inertia and CSRF-expiration layers, so it may read the request's user, its locale and the policy's nonce, which `vite.CSPNonce(r)` returns.

A middleware that writes the session, such as one that keeps the last page visited, first asks [`halogen.IsSessionReadOnly`](https://pkg.go.dev/halogenhq.dev/halogen#IsSessionReadOnly), which takes the request. Polls, deferred props and [the other requests that only read the session](../deployment/deployment.md#run-one-write-of-a-session-at-a-time) save nothing in it. A write there fails the request in tests and under `APP_DEBUG`, and is reported in production.

## Choose the boundary

| Method | Runs after | Includes |
|---|---|---|
| `Middleware` | The panel's base stack | Login and protected routes |
| `AuthMiddleware` | Authentication and panel admission | Authenticated routes |
| `TenantMiddleware` | Tenant lookup and membership checks | Routes under the selected tenant |

For example, set private cache headers at each boundary with Laravel Go's `middleware.CacheHeaders`:

::include[../../../go/examples/shop/docs/panels/middleware/cache/panel.go#panels/middleware/3]{meta='title="admin/panel.go"'}

Use `AuthMiddleware` when your code requires a logged-in user. Email verification and second-factor gates follow this application middleware. Use `TenantMiddleware` when the check requires the selected store, which `tenancy.Key` reads from the request.

The panel registers its routes with `app.Bare`, under its own stack. Don't wrap them in the application's `Web` group: a second Inertia middleware disagrees on the asset version and turns visits into repeated `409` responses.

## Add application endpoints

`Panel.Routes` registers endpoints under the panel path and base stack, accessible to guests. `AuthenticatedRoutes` adds authentication and panel admission. Both remain at the panel root in a tenant-aware panel. A route's handler must perform any record-level authorization it needs. An endpoint whose form validates as the user types calls Laravel's [`Precognitive`](https://laravel.com/go/docs/0.x/validation#precognition) on its route, and answers `400` to those requests without it.

Fixed application routes take precedence over resource slugs, since Laravel Go's router chooses the most specific route. Give them distinct paths, and name each route after what it does, as `route.Get("/stock-alerts/low-stock", lowStock).Name("stock-alerts.low-stock")` does, which the panel prefixes with `halogen.admin.`.

Write transactions, post-save redirects and form defaults belong in [Panel configuration](configuration.md). Upload disks and retention belong in [Store uploads and generated files](../deployment/files.md).

## See also

- How-to: [Set up a tenant-aware panel](../../users-and-access/tenancy.md#set-up)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
- Testing: [Test authorization](../testing/authorization.md)
