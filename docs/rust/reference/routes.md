---
title: Route registration and typed URLs
description: Register panels and construct URLs under their panel, tenant, cluster and parent-record context.
type: reference
related:
  - panels
  - resources/linking
  - shared/routes
prerequisites:
  - concepts/schema-and-renderers
---

Register the panel as a provider, and build each link from the page or resource that owns its destination. The [route catalogue](../../shared/routes.md) lists the HTTP methods, responses and endpoint limits.

## How names become URLs

| Segment | Default | Example | Override |
|---|---|---|---|
| Resource | Model name with the final word pluralized | `OrderItem` → `order-items` | `slug` on `#[halogen::resource]` |
| Page | Page name without `Page` | `StockReportPage` → `stock-report` | `slug` on `#[halogen::page]`, or the `SLUG` of a custom page's or a dashboard's `PanelPage` |
| Cluster | Cluster name without `Cluster` | `CatalogCluster` → `catalog` | `slug` in the `#[cluster(..)]` of `#[derive(halogen::Cluster)]` |
| Action | Declared action name | `MarkAsShipped` → `mark-as-shipped` | `#[action(id = "..")]` with `#[derive(halogen::Action)]` |
| Widget | Declared widget name | `RevenuePerWeek` → `revenue-per-week` | `#[widget(name = "..")]` with `#[derive(Widget)]` |

The naming rule splits at non-alphanumeric separators, and before a capital that follows a lowercase letter or a digit. A run of capitals stays one word unless its last capital starts the next word, so `HTTPLog` gives `http-log` and `Top10Product` gives `top10-product` before pluralization.

IDs join lowercase words with hyphens, and labels with spaces. Resource plurals include `Person` → `people` and the unchanged `media`. Declare an explicit kebab-case ID when links must survive a rename. The macros check literal declarations, and the boot check checks the slugs given at run time.

## The middleware stack

Import `Application` and `ApplicationBuilder` in `src/app.rs`, and add `crate::admin::panel()` to the providers in your `configure` function.

::include[../../../rust/examples/shop/docs/reference/src/routes.rs#reference/routes/1]{meta='title="src/app.rs"'}

The provider mounts its routes through `routing().routes()`. Keep the application's `web()` group on the application's own routes. That group around the panel adds a second Inertia middleware, and the two disagree on the asset version, which answers every Inertia visit with a `409`.

Every page of the panel runs these layers, outermost first:

| Layer | Responsibility |
|---|---|
| Compression | Negotiate Brotli or gzip. |
| Content security policy | Send the panel's [policy](../deployment/csp.md) on every response, a refusal and the maintenance page included. |
| `EncryptCookies` | Encrypt every cookie but the browser's theme, colour scheme and sidebar settings. |
| Maintenance | Hold the request while `halogen:down` is on, unless the browser has the bypass cookie. |
| The session's lock | Run [one write of a session at a time](../deployment/deployment.md#run-one-write-of-a-session-at-a-time), and answer `423` with `Retry-After` when the lock stays taken. |
| `StartSession` | Open the session, and save it after a request that writes it. |
| The ended session | Answer a write with `401` once nobody is logged in, so that the page keeps its form. |
| The request's context | Apply `Panel::locale` or `locale_with` and the time zone, record a login that a remember cookie brought back, and choose the light, dark or system appearance. |
| `HandleInertiaRequests` | Supply the shared props, the asset version and `noindex, nofollow`. |
| The page's response | Share the navigation, show the maintenance page for a held request, and check the CSRF token, whose failure a visit shows as a toast. |
| `Panel::middleware` | Run your [panel middleware](../../panels/index.md#middleware). |

A protected route then lets the user in, through the panel's access check, and runs `Panel::auth_middleware`. The account's checks follow in one order: a verified email address, the second factor's challenge, the second factor that the panel requires, and a recent password confirmation for a page or an action that asks for one. A tenant's routes add the tenant's checks.

## Assets and probes

The renderer serves its assets under its vendor namespace. The panel answers at the URLs of the theme, the stylesheets and the asset modules that it loads from `public`, so declare no route of your own there. The framework's `/up` answers liveness probes. An enabled `{panel}/ready` checks database and storage access, and answers `204` or `503` without diagnostic details.

## Login and account pages

Login and the second-factor challenge sit on the panel's outer path, at the slugs their page registrations give. Their URL helpers keep a tenant's segment off the routes that run before a tenant is chosen.

## The panel's own routes

The boot check refuses a resource or a page that claims one of the panel's own segments. The [MCP server](../integrations/mcp-server.md#enable-the-server) and the [HTTP API](../integrations/http-api.md#enable-the-api) add client routes outside the browser's session.

## Pages, dashboards and clusters

`url()` on a schema page or a custom page gives its URL in Admin, and `url_in::<W>()` its URL in the panel `W`. A page's cluster, from its `PanelPage::CLUSTER` or its registration, puts the cluster's prefix before its slug. The home dashboard takes the panel's root.

## A resource's routes

Pass `ResourcePage::Index` to the resource's `url` for its list, and a record's route key for one of the record's pages. Shop's `edit_order` takes `&Order` and returns `laravel::Result<String>`, so the caller propagates a URL error.

::include[../../../rust/examples/shop/docs/reference/src/routes.rs#reference/routes/2]{meta='title="src/admin/links.rs"'}

`ResourcePage::Edit` takes the order number here. Build the link inside a request, or inside the test panel's `scope`.

## Under a tenant

Choose the tenant before you build the URL. Path tenancy adds a segment, and domain tenancy chooses the host. A nested resource also takes its parent record's key. A URL never grants access to a record outside its parent's or its tenant's scope.

## Throttles

Check the [endpoint limits](../../shared/routes.md) of the route you call. Configure trusted proxies, so that the limits by network tell clients apart.

## A list's query string

Build searches, sorts and filters with the [typed table helpers](../testing/tables.md). Query names are snake case, and attributes keep their database names. The [query reference](../../shared/records.md#query) covers nested filters, cleared state and saved views.

## Other query strings

Keep each page's query namespace when you link to a filtered dashboard or an embedded table: `table[page]=2` pages a page's table, while `page=2` pages a resource's list.

## See also

- **How-to** [Link to pages and actions](../resources/linking.md)
- **Testing** [Test resource pages and writes](../testing/resources.md)
- **Explanation** [How a panel handles a request](../concepts/request-lifecycle.md)
