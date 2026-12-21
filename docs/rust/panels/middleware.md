---
title: "Add panel middleware"
description: Add middleware at the panel, authenticated-user or tenant boundary without duplicating the panel’s request stack.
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

To measure how long a panel request takes, add a response header to both login and protected pages. The [panel's request stack](../concepts/request-lifecycle.md) already provides the session, Inertia and CSRF checks.

## Define request middleware

Import `middleware`, `Request`, `Next` and `Response` from `laravel::http`. The async function `add_server_timing` starts a timer before calling `next.run(request)`. It returns the response with the elapsed milliseconds in `server-timing`.

::include[../../../rust/examples/shop/src/http/middleware/server_timing.rs#panels/middleware/1]{meta='title="src/http/middleware/server_timing.rs"'}

## Register the middleware

Export `add_server_timing` from `crate::http::middleware`. Pass the function to `Panel::middleware` in `panel()`.

::include[../../../rust/examples/shop/docs/panels/src/middleware.rs#panels/middleware/2]{meta='title="src/admin/mod.rs"'}

Each call adds a layer inside the panel's session, locale, appearance, Inertia, CSRF and [Content Security Policy](../deployment/csp.md) handling. Your function can read the nonce with `laravel::view::csp_nonce()`. The timer measures only the work downstream of the function.

A middleware that writes the session, such as one that keeps the last page visited, first asks [`halogen::is_session_read_only`](https://docs.rs/halogen/latest/halogen/fn.is_session_read_only.html), which takes the request. Polls, deferred props and [the other requests that only read the session](../deployment/deployment.md#run-one-write-of-a-session-at-a-time) save nothing in it. A write there fails the request in tests and under `APP_DEBUG`, and is reported in production.

## Choose the boundary

Choose the earliest point where your code has the information it needs.

| Method | When it runs | Example |
|---|---|---|
| `middleware` | Inside the base stack, including login | Measure page requests |
| `auth_middleware` | After admission on protected routes | Set caching rules for account pages |
| `tenant_middleware` | After tenant lookup and membership checks | Read `halogen::tenancy::key::<Store>()?` |

For different cache rules, import `laravel::http::middleware::CacheHeaders`. This version of `panel()` registers a private revalidation rule on the base stack and a private `no_store` rule on the authenticated stack.

::include[../../../rust/examples/shop/docs/panels/src/middleware.rs#panels/middleware/3]{meta='title="src/admin/mod.rs"'}

Email verification and second-factor checks follow `auth_middleware`. With [guest access](../../users-and-access/authorization.md#guest-access), that middleware also runs on public lists and View pages. Allow for a missing user there. The subscription check follows `tenant_middleware`.

Live validation sends the save's own request with `Precognition: true`, and it passes through all three. `request.is_attempting_precognition()` tells your middleware so, for one that counts saves or records a user's activity. `request.is_precognitive()` is `false` there: the panel's handlers validate these requests themselves, so none of its routes is marked `.precognitive()`. The panel reads the header after your middleware and takes it out of the request, and no handler sees it.

Keep the provider's `routing().routes()` registration outside your application's `web()` group. A second Inertia layer can cause repeated `409` responses.

## Add application endpoints

Register guest endpoints with `Panel::routes`. Use `Panel::authenticated_routes` for endpoints that require panel admission. Both mount at the panel root, even when a tenant has its own URL prefix. Check access to individual records in the handler. An endpoint of yours that takes [live validation](https://laravel.com/rust/docs/0.x/validation#enabling-precognition-on-a-route) is marked `.precognitive()`, as in the rest of your application.

A fixed endpoint wins over a resource slug for the methods that it takes. Give each endpoint a distinct path, so a `GET` won't hide a list and a `POST` won't take the place of a create.

## See also

- **How-to** [Set up a tenant-aware panel](../../users-and-access/tenancy.md#set-up)
- **Explanation** [Security boundaries](../concepts/security.md)
- **Testing** [Test authorization](../testing/authorization.md)
