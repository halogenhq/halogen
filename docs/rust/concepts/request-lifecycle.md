---
title: How a panel handles a request
description: How a panel request passes middleware, access checks and record scopes before returning Inertia props to its renderer.
type: explanation
related:
  - concepts/authorization
  - concepts/writes
  - concepts/schema-and-renderers
  - panels/middleware
  - reference/routes
---

A panel request starts with a URL and ends with either a page, a redirect or an error. Its order of checks explains why an order can be absent from a list, why a direct link can return `404`, and why a save can return to the form. Follow a Shop staff member opening `/admin/orders/10263/edit`.

## Routes and middleware

The panel registers routes beneath `/admin` with its own middleware stack. Requests use that stack rather than your application's `web` group.

The common middleware runs compression, encrypted cookies, the session, locale selection, appearance, Inertia and request-forgery protection, followed by middleware registered with `Panel::middleware`. On protected routes, `Authenticate` resolves the user and checks the panel's access rule. A guest is redirected to login with the intended URL remembered; a signed-in user denied by `AdminPolicy::view_panel` receives `403`. `Panel::auth_middleware` runs after authentication.

The remaining gates enforce email verification, a second-factor challenge, required second-factor setup and password confirmation where configured. Their own challenge pages are exempt from the gates that lead to them.

## The tenant and the record

A tenant panel identifies the tenant from its URL or domain before serving tenant records. An absent tenant and a tenant the user cannot access both return `404`. The identified tenant enters the request's hidden context, which constrains resource queries.

The edit handler finds order `10263` using the model's route key, within the tenant boundary and the resource's `query` scope. A malformed key or a record outside that scope returns `404`. For a record it can find, the handler asks `OrderPolicy::update` before serving the edit page.

These checks run on each request. Navigation and row buttons carry the server's answers for display, but sending a request by hand still reaches the same policy and scope. The panel access rule is memoized within the request, so shared props and authentication reuse its answer.

## Props and the response

The handler builds the resource's [schema](schema-and-renderers.md), the permitted record values, action states, heading and breadcrumbs. Shared props supply the panel shell, user and translations. Expensive props use closures so partial visits can leave their work out.

The initial page response is HTML containing the Inertia page data and loading the renderer's bundle. Inertia navigation requests receive JSON page data. A page name such as `Halogen/Resources/Edit` selects the [renderer](schema-and-renderers.md) component that draws it. History is encrypted by default, and logout clears its encryption key.

```text
request ─► panel routes ─► common middleware ─► authentication and access
        ─► auth middleware ─► gates ─► tenant identification
        ─► scoped record lookup and policy ─► props ─► Inertia ─► renderer
```

The sequence is routing, common middleware, authentication, configured gates, tenant identification, the handler's checks, prop resolution and rendering.

## Writes and partial visits

Saving the order sends a `PATCH` to `/admin/orders/10263`. It passes the same request checks before the resource runs [the life of a write](writes.md). Validation, hooks, version checks and the write determine the result; the handler returns a redirect and feedback for the user.

If an ordinary Inertia save fails the CSRF check after a session expires, the default error-notification behavior redirects back with an expiry toast. The form stays in place. JSON and Precognition requests retain the request-forgery error response.

A partial reload names the props it needs. Reloading the bell's unread count leaves the orders query unevaluated. Tab counts are deferred until after the list arrives, and widgets can load when visible. The resource schema uses an Inertia `once` prop keyed by its visible content, allowing the browser to reuse it between resource pages. [Performance](performance.md) explains these costs.

## Why it works this way

Owning the middleware stack gives the panel a defined place for sessions, Inertia, request-forgery protection and your middleware. Adding the application's `web` stack would also add its Inertia middleware; two instances can answer each other's version checks with repeated `409` responses.

Inertia keeps routing, redirects, validation and authorization in server handlers while providing browser navigation without full document loads. Filament's Livewire components use a different request lifecycle; Halogen reconstructs the page from the request, session and database rather than a server component's retained state.

Scoping before record authorization hides whether an unreachable record exists. A policy denial for a reachable record remains a distinct `403`.

## See also

- Concept: [Authorization](authorization.md)
- Concept: [The life of a write](writes.md)
- How-to: [Add middleware and change requests](../panels/middleware.md)
- Reference: [Routes and query strings](../reference/routes.md)
