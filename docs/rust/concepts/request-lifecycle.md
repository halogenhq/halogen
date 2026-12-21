---
title: How a panel handles a request
description: Follow a visit through panel middleware, access checks, scoped record lookup and Inertia prop resolution.
type: explanation
related:
  - users-and-access/authorization
  - concepts/writes
  - concepts/schema-and-renderers
  - panels
---

A request to `/admin/orders/10263/edit` has to establish who is asking, which order is reachable and whether editing is permitted. That sequence explains the difference between a login redirect, a missing record and a policy denial.

## Routes and the panel stack

The panel registers routes through the application's `routing().routes()`. It supplies its own middleware rather than using the application's `web` group. The common stack handles cookies, sessions, locale, appearance, Inertia and request-forgery checks. Your `Panel::middleware` runs inside that environment.

On protected routes, `Authenticate` resolves the panel user and evaluates the panel access rule. A guest goes to login, with the intended URL remembered for an ordinary page visit. An authenticated user denied entry receives `403`. Additional `Panel::auth_middleware` runs after entry is allowed.

Configured email verification, multi-factor authentication and password confirmation introduce their own gates. Their challenge routes must remain reachable so users can satisfy those requirements. Shared props and authentication reuse the panel access answer within one request; a later request asks again.

## Tenant and record lookup

A tenant panel identifies its tenant before resolving tenant records. Both an inaccessible tenant and a missing tenant return `404`. The tenant enters hidden request context and constrains resource queries.

The handler resolves `10263` through the order's route key, within tenant ownership and the resource's `query` scope. Invalid keys and unreachable records return `404`. Only a reachable record reaches `OrderPolicy::update` for the edit request.

Navigation and buttons reflect earlier server answers. They aren't evidence that a later operation is authorized. A request made directly to the URL still passes the same scope and policy checks.

## Page data and drawing

The handler supplies permitted record values, the visible resource schema, action states, headings and breadcrumbs. Shared props describe branding, navigation and the signed-in user. Closures defer database work until Inertia resolves the requested props.

The first visit returns HTML containing the Inertia page. Later Inertia visits return page JSON. `Halogen/Resources/Edit` identifies the renderer page that draws the form. The schema describes controls; record props carry their values.

```text
route → common middleware → authentication and panel access
      → authenticated middleware and configured gates
      → tenant → scoped record → policy → props → renderer
```

In order: match the route, run middleware, establish access, resolve the tenant and record, authorize the operation, resolve props and draw the page. The [wire reference](../../shared/schema.md) describes the payload separately from this server sequence.

## Writes and partial visits

Saving sends `PATCH /admin/orders/10263`. It repeats access and record checks before validation and the [write lifecycle](writes.md). A successful save redirects with feedback. Validation errors return the form's field errors without a write.

A partial reload asks for named props. Reloading notification state can leave the orders query unevaluated. Tab counts can arrive after the list, and widgets can wait until visible. The reloads that a page sends by itself only read the session, so its widgets load side by side while [the writes of a session take turns](../../test-and-deploy/deployment.md#run-one-write-of-a-session-at-a-time). A search or a filter that the user picks saves it, as a visit to a page does. Reusing a schema through an Inertia `once` prop saves transfer work while request authorization still runs.

An ordinary Inertia submission whose CSRF token has expired returns to its form with **The page expired, so nothing was saved. Try again.** JSON and Precognition requests retain their error response. A submission in an [ended session](../../test-and-deploy/deployment.md#run-one-write-of-a-session-at-a-time) gets a `401`, and its form waits for the user to log in again. History encryption protects cached page data in a secure browser context, and logout clears its key.

## Why it works this way

Owning the stack puts panel sessions, Inertia and CSRF handling in a defined order. Installing another Inertia middleware through `web` can produce repeated `409` version responses. Add application middleware through the panel's documented entry points.

Inertia keeps routes and validation on the server while supporting SPA navigation. PHP Filament's Livewire components have a different request model. Halogen reconstructs decisions from the current request and database, which also gives tests a request boundary they can exercise.

Scoping before policy checks avoids revealing whether an unreachable key exists. A denied operation on a reachable record can still report the policy failure.

## See also

- How-to: [Add panel middleware](../../panels/index.md#middleware)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md)
- Reference: [Routes and query strings](../../resources/labels-and-urls.md)
- Testing: [Test resources](../../test-and-deploy/test-resources.md)
