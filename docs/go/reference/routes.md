---
title: Route registration and typed URLs
description: Register panels and construct URLs under their panel, tenant, cluster and parent-record context.
type: reference
related:
  - panels/middleware
  - resources/linking
  - shared/routes
prerequisites:
  - concepts/schema-and-renderers
---

List the panel among the application's packages and build destinations through the URL helpers of its resources and pages. The [shared route catalogue](../../shared/routes.md) owns endpoint methods, responses and query grammar.

## How names become URLs

The contract's naming rule derives IDs from declared names. Split before a capital following a lowercase letter or digit and at non-alphanumeric separators; a capital run stays one word. Join words in lowercase with dashes. Resource slugs pluralize the last word. Labels join words with spaces. Explicit IDs and slugs use kebab case.

The boot checks each slug and name that a setter declares. Declare a stable one when a derived one would break application links; labels that derive keys require links and tests to use their resulting key. The final capital of a capital run begins the following word when lowercase follows: `HTTPLog` gives `http-log`. Digits stay with the preceding word: `Top10Product` gives `top10-product`. English irregular plurals apply, including `Person` to `people`; uncountable `media` stays unchanged.

| Segment | Derived from | Example | Declared with |
|---|---|---|---|
| `{resource}` | The model's type name, its last word in the plural | `OrderItem` → `order-items` | `Resource.Slug("..")` |
| `{page}` | A schema page's title, or a custom page's `Slug` method | `NewPage("Stock report", ..)` → `stock-report` | `Page.Slug("..")` |
| `{cluster}` | The cluster's title | `NewCluster("Catalog")` → `catalog` | `Cluster.Slug("..")` |
| `{action}` | The action's type name | `MarkAsShipped` → `mark-as-shipped` | `Definition.Name("..")` |
| `{widget}` | The widget's type name | `RevenuePerWeek` → `revenue-per-week` | A `Name() string` method on the widget |

A route's name is `halogen.<panel>.<slug>.<verb>`, with Laravel's resource verbs, such as `halogen.admin.orders.edit`.

## The middleware stack

The panel is a `laravel.Package`, which registers its routes with `Registrar.Bare` and Halogen's own stack. The application's `web` group would install another Inertia middleware, and two nested ones disagree on the asset version. List the panel beside Halogen's commands:

::include[../../../go/examples/shop/bootstrap/app.go#reference/routes/1]{meta='title="bootstrap/app.go"'}

The panel takes the session's parts from the application's web stack, `EncryptCookies`, `StartSession` and `ValidateCSRFToken`, as the application configured them, so a change to one, such as the CSRF check's `Except`, reaches the panel too. Application web routes keep their own web stack.

| Layer | Does |
|---|---|
| Compression | Sends documents and JSON with gzip to a client that accepts it, and images, fonts, CSV downloads, event streams and streamed responses as they are |
| Content Security Policy | Sends the panel's policy with the request's nonce |
| `EncryptCookies` | Encrypts the panel's cookies, apart from the theme's, the color scheme's and the sidebar's, which the browser writes |
| The session's lock | Runs [one write of a session at a time](../deployment/deployment.md#run-one-write-of-a-session-at-a-time), and answers `423` with `Retry-After` when it can't get the lock |
| `StartSession` | The session, which a request that only reads it doesn't save |
| `auth.Session` | The panel's user, from the session |
| The locale | The request's locale, time zone and formatting locale, from `Panel.Locale` or `LocaleFunc` |
| `inertia.Middleware` | The shared props, the asset version, the root view and the error page |
| Toasts | Collects the request's toasts into the `toasts` flash |
| Accounts | Sends a visit that needs the password again to its confirmation |
| `ValidateCSRFToken` | The CSRF check, which answers an expired token with a toast rather than an error page |
| `Panel.Middleware` | Your middleware for the whole panel |

## Assets and probes

Renderer assets live beneath the renderer's asset namespace, and an embedded asset module's beneath its own. The panel answers at the URLs of the theme, the stylesheets and the asset modules that it loads from the public directory, with gzip and, at the URL that its pages load, a year in the browser's cache. It answers `GET {path}/lang/{locale}.js` with the [messages of a locale](../../shared/catalog.md#the-catalogs-module) in the same way. Declare no route of your own there. Liveness is the application's `laravel.Routes{Health: "/up"}`; `Panel.ReadinessRoute` answers `GET {path}/ready` with the doctor's database and storage checks and returns no finding details.

## Login and account pages

Authentication and challenge flows use the panel's outer path. Their page registrations determine slugs. Keep the helpers' URLs rather than concatenating tenant path segments.

## The panel's own routes

The panel reserves its built-in segments. A resource or page claiming a reserved one fails the boot check. The [MCP server](../../integrations/mcp-server.md#enable-the-server) answers at `{path}/mcp` and the [HTTP API](../../integrations/http-api.md#enable-the-api) at `{path}/api`, both outside the browser's session, and the API reserves `actions`, `runs` and `search` under it. The [shared route catalogue](../../shared/routes.md) defines methods, responses and query grammar.

## Pages, dashboards and clusters

A schema page's `URL(ctx)` and a dashboard's `URL(ctx)` target the panel of the request on `ctx`, and `halogen.PageURL(ctx, page)` a custom page's; their `URLIn` forms select another panel. Cluster prefixes are included by registration, and the home dashboard uses the panel root.

## A resource's routes

Prefer the resource's `IndexURL`, `CreateURL`, `EditURL` and `ViewURL` to handwritten strings, each of which takes the request's context. Record keys follow the model's route key. Build context-sensitive links within a request or a test's request.

::include[../../../go/examples/shop/docs/reference/routes/admin/links.go#reference/routes/2]{meta='title="admin/links.go"'}

`EditURLIn`, `ViewURLIn`, `IndexURLIn` and `CreateURLIn` name another panel that lists the resource.

## Under a tenant

Select the tenant before constructing URLs. Path tenancy adds its segment; domain tenancy selects its host instead. Parent-record context also shapes nested-resource routes. Foreign parent or tenant records remain outside scope.

## Throttles

Throttle behavior belongs to the endpoint contract. Configure trusted proxies so limits by network tell clients apart. The [shared routes](../../shared/routes.md) list endpoint budgets and status behavior.

## A list's query string

The list's query string encodes search, sort and filters. Query names use snake_case; record attributes retain database column names. See the [shared query reference](../../shared/query.md) for encoding, clearing filters and saved state.

## Other query strings

Each page family namespaces its own query state, including widget and table state. Preserve these namespaces when creating application links rather than flattening them into list parameters.

## See also

- How-to: [Add panel middleware](../panels/middleware.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
- Explanation: [How a panel handles a request](../concepts/request-lifecycle.md)
