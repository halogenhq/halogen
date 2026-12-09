---
title: How a panel handles a request
description: The path of a request through a panel, from its middleware stack and access checks to the policy, the props and the renderer that draws the page.
type: concept
related:
  - core-concepts/authorization
  - core-concepts/writes
  - core-concepts/schema
  - panels/middleware
  - reference/routes
---

Most of what a panel does, and most of what surprises you about it, follows from the order in which a request meets its checks. This page follows a staff member of the Shop opening `/admin/orders/10263/edit`, from the URL to the page the browser draws, and then the save they send back.

## The path, step by step

1. **The panel's routes.** The panel registers its routes under its own path, `/admin`, with a middleware stack of its own. Your application's `web` group never sees the request.
2. **The panel's middleware.** Compression, encrypted cookies, the session, the request's locale, the user's light or dark appearance, Inertia, and the CSRF check run in that order, then any middleware you add with `Panel::middleware`.
3. **Who the user is.** `Authenticate` sends a guest to the panel's login page and remembers the URL they asked for. A logged-in user meets the panel's access rule, `AdminPolicy::view_panel` in Shop. A user it refuses gets a `403`. Middleware you add with `Panel::auth_middleware` runs next.
4. **The gates.** A user who must verify their email address, answer a second-factor challenge, set up a second factor or confirm their password is stopped at that page before any other.
5. **The tenant.** In a panel with tenants, the panel finds the tenant that the URL or the host names. A tenant that doesn't exist and one the user doesn't belong to both answer `404`. The tenant's key goes into the request's hidden context, where every query of the request reads it.
6. **The handler.** The resource's handler asks the policy, `OrderPolicy::update` for an edit page. It looks the record up by its route key within the tenant's records and the resource's `query` scope. A record outside the scope, or a key that doesn't parse as the model's key type, answers `404`.
7. **The props.** The handler builds the page's props: the resource's [schema](schema.md) as this user may see it, the record cut down to the columns the page shows, what the user may do with it, the page's heading and breadcrumbs. Each prop is a closure that runs only when the visit asks for it.
8. **The response.** The first visit gets an HTML page that holds the props and loads the renderer's bundle. Every later visit gets the props alone, as JSON, and the renderer swaps the page in place. The page component is named by its kind, such as `Halogen/Resources/Edit`.
9. **The renderer.** In the browser, the [renderer](frontend.md) draws the page from its props. The browser keeps the page in its history, encrypted with a key that the logout drops.

```text
request ─► panel routes ─► panel middleware ─► Authenticate ─► auth middleware
        ─► gates ─► tenant ─► handler: policy, scope, record ─► props
        ─► Inertia response ─► renderer
```

## The checks run on every request

Nothing about a user's access is decided once and kept. The access rule runs on each request, so a user whose access you revoke is out at their next click. Each handler asks its policy again, and each record is looked up within the scope again. The browser holds what the user may do with each row only to draw the right buttons. The server never trusts it.

The access rule runs once per request even when several parts of the page ask for it: the props that every page shares ask first, and `Authenticate` reuses the answer.

## A write takes the same road

When the staff member saves the order, the browser sends the form with Inertia as a `PATCH` to `/admin/orders/10263`. The request passes the same middleware, the CSRF check, the access rule, the gates and the tenant. The handler then runs the steps of [the life of a write](writes.md): the policy, the version check, validation, the hooks, the write and its event, in a transaction. It answers with a redirect and a toast, and the browser follows the redirect with a visit that asks only for the props that changed.

A save whose session expired meanwhile doesn't lose the form. The CSRF check fails, and the panel answers an Inertia visit with a redirect back and a toast that asks the user to try again, so the page and what they typed stay.

## Partial reloads

Inertia lets a visit ask for some props and not others. The panel builds every prop of its list and record pages as a closure, so a visit computes only what it asks for:

- The bell's unread count reloads alone, and the list's records aren't read.
- The list's tab counts load after the page, so the rows show first.
- A widget loads when it scrolls into view.
- The resource's schema and the navigation are kept by the browser between visits, under a key that changes when what the user may see changes. A visit from the list to the edit page sends the schema only when it differs.

[Performance](performance.md) lists what each visit computes and what it costs.

## Why it works this way

**A middleware stack of the panel's own.** The panel needs its session, CSRF check, locale, Inertia middleware and Content Security Policy in a fixed order, and it can't rely on how your `web` group is built. Running both would put two Inertia middlewares on one request, whose version checks answer `409` to each other in a loop. Your own middleware joins through `Panel::middleware` and `Panel::auth_middleware`, at a known place in the stack.

**Inertia, not an API and a client router.** Each page is a server response, so routing, redirects, validation errors and authorization stay on the server, as in any Laravel for Rust application. The browser gets a single-page app's navigation without a JSON API to secure and version beside the pages.

**Checks fail closed.** A request the panel can't place, such as one under a tenant the user doesn't belong to, reaches nothing. A missing record and a forbidden one look the same from outside, so a URL never tells a user which records exist.

:::note[Coming from Filament]
Filament renders each page on the server with Livewire and updates it over Livewire's own requests. A Halogen page is an Inertia response whose props the renderer draws, so there are no component classes holding state between requests: each request starts from the URL, the session and the database.
:::

## See also

- Concept: [Authorization](authorization.md)
- Concept: [The life of a write](writes.md)
- How-to: [Add middleware and change requests](../panels/middleware.md)
- Reference: [Routes and query strings](../reference/routes.md)
