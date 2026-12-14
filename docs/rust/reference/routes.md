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

Register the panel as a provider and build links with the page or resource that owns the destination. The [route catalogue](../../shared/routes.md) lists HTTP methods, responses and endpoint limits.

## How names become URLs

| Segment | Default | Example | Override |
|---|---|---|---|
| Resource | Model name with the final word pluralized | `OrderItem` → `order-items` | `slug` on `#[halogen::resource]` |
| Page | Page name without `Page` | `StockReportPage` → `stock-report` | `slug` on `#[halogen::page]` |
| Cluster | Cluster name without `Cluster` | `CatalogCluster` → `catalog` | `slug` on `#[halogen::cluster]` |
| Action | Declared action name | `MarkAsShipped` → `mark-as-shipped` | `#[action(id = "..")]` with `#[derive(halogen::Action)]` |
| Widget | Declared widget name | `RevenuePerWeek` → `revenue-per-week` | `#[widget(name = "..")]` with `#[derive(Widget)]` |

The naming rule splits at non-alphanumeric separators and before a capital following a lowercase letter or digit. A run of capitals stays together unless its last capital begins another word. For example, `HTTPLog` yields `http-log` and `Top10Product` yields `top10-product` before pluralization.

IDs join lowercase words with dashes. Labels use spaces. Resource plurals include `Person` → `people` and the unchanged `media`. Choose an explicit kebab-case ID when links need to survive a rename. Macros check literal declarations. Boot checks slugs supplied at runtime.

## The middleware stack

Import `Application` and `ApplicationBuilder` in `src/app.rs`. In your existing `configure` function, add `crate::admin::panel()` to the providers.

::include[../../../rust/examples/shop/docs/reference/src/routes.rs#reference/routes/1]{meta='title="src/app.rs"'}

The provider mounts its routes through `routing().routes()`. Keep the application's `web()` group on its own routes. Nesting that group around the panel adds a second Inertia middleware. Disagreement over the asset version can turn every Inertia visit into a `409`.

| Layer | Responsibility |
|---|---|
| Compression | Negotiate Brotli or gzip. |
| `EncryptCookies` | Encrypt cookies except the browser's theme, color scheme and sidebar settings. |
| `StartSession` | Open the session. |
| `SetLocale` | Apply `Panel::locale` or `locale_with`. |
| `HandleAppearance` | Choose light, dark or system appearance. |
| `HandleInertiaRequests` | Supply shared props, asset version and `noindex, nofollow`. |
| `PageExpired` | Show a toast for an expired CSRF token. |
| `Panel::middleware` | Run your [panel middleware](../panels/middleware.md). |

The stack also establishes the panel context and content security policy. Protected routes apply authentication, panel access and the relevant tenant checks.

## Assets and probes

The renderer serves assets under its vendor namespace. Use the framework's `/up` for liveness. An enabled `{panel}/ready` checks database and storage access and returns `204` or `503` without diagnostic details.

## Login and account pages

Login and second-factor challenges use the panel's outer path. Page registrations determine the slugs. Use their URL helpers so a tenant segment stays off routes that run before tenant selection.

## The panel's own routes

Boot rejects a resource or page that claims a reserved segment. Enabling the [MCP server](../integrations/mcp-server.md#enable-the-server) or [HTTP API](../integrations/http-api.md#enable-the-api) adds client routes outside the browser session.

## Pages, dashboards and clusters

Call `url()` on a schema or custom page for Admin. Use `url_in::<P>()` for another panel. Registration supplies cluster prefixes. The home dashboard occupies the panel root.

## A resource's routes

Pass `ResourcePage::Index` to the resource's `url` method for a list. For a record, supply its route key. Shop's `edit_order` takes `&Order` and returns `laravel::Result<String>` so the caller can propagate a URL error.

::include[../../../rust/examples/shop/docs/reference/src/routes.rs#reference/routes/2]{meta='title="src/admin/links.rs"'}

`ResourcePage::Edit` takes the order number here. Build the link inside a request or the test panel's `scope`.

## Under a tenant

Select the tenant before constructing the URL. Path tenancy adds a segment and domain tenancy chooses the host. For a nested resource, supply the parent record's key too. A URL can't grant access to a record outside the parent or tenant scope.

## Throttles

Check the [endpoint limits](../../shared/routes.md) for the route you're calling. Configure trusted proxies so address-based limits identify the client.

## A list's query string

Use [typed table helpers](../testing/tables.md) for searches, sorts and filters. Query names use snake case and attributes keep their database names. The [query reference](../../shared/query.md) covers nested filters, clearing state and saved views.

## Other query strings

Keep each page's query namespace when linking to a filtered dashboard or embedded table. For example, `table[page]=2` changes the page's table while `page=2` addresses a resource list.

## See also

- **How-to** [Link to pages and actions](../resources/linking.md)
- **Testing** [Test resource pages and writes](../testing/resources.md)
- **Explanation** [How a panel handles a request](../concepts/request-lifecycle.md)
