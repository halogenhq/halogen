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

Register the panel as an application provider and build destinations through typed resource and page helpers. The [shared route catalogue](../../shared/routes.md) owns endpoint methods, responses and query grammar.

## How names become URLs

The contract’s naming rule derives IDs from declared names. Split before a capital following a lowercase letter or digit and at non-alphanumeric separators; a capital run stays one word. Join words in lowercase with dashes. Resource slugs pluralize the last word. Labels join words with spaces. Explicit IDs and slugs use kebab case.

Macros check declared names at compilation. Runtime page and dashboard slugs are checked at boot. Declare a stable ID when a derived one would break application links; labels that derive keys require links and tests to use their resulting key. The final capital of a capital run begins the following word when lowercase follows: `HTTPLog` gives `http-log`. Digits stay with the preceding word: `Top10Product` gives `top10-product`. English irregular plurals apply, including `Person` to `people`; uncountable `media` stays unchanged.

| Segment | Derived from | Example | Declared with |
|---|---|---|---|
| `{resource}` | The model's name, its last word in the plural | `OrderItem` → `order-items` | `slug = ".."` on `#[halogen::resource]` |
| `{page}` | The page's type without `Page` | `StockReportPage` → `stock-report` | `slug = ".."` on `#[halogen::page]` |
| `{cluster}` | The cluster's type without `Cluster` | `CatalogCluster` → `catalog` | `slug = ".."` on `#[halogen::cluster]` |
| `{action}` | The action's type | `MarkAsShipped` → `mark-as-shipped` | `#[action(id = "..")]` beside `#[derive(halogen::Action)]` |
| `{widget}` | The widget's type | `RevenuePerWeek` → `revenue-per-week` | `#[widget(name = "..")]` beside `#[derive(Widget)]` |

## The middleware stack

Register panel routes through `routing().routes()` and Halogen’s provider stack. The framework’s `web()` stack would install another Inertia middleware. Halogen selects panel context, session, CSP, authentication, access and tenant middleware for its own routes. Custom panel middleware runs inside that context. Register the panel as an application provider; it mounts its own routes through the framework’s ordinary route collection. Application web routes can use their own web stack separately.

```rust,standalone_crate {title="src/app.rs"}
# use app::*;
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure().with_providers(|providers| {
        providers.add(crate::admin::panel());
    })
}
# fn main() {}
```

| Layer | Does |
|---|---|
| Compression | Brotli or gzip, as the browser accepts |
| `EncryptCookies` | Encrypts the panel's cookies, apart from the theme's, the color scheme's and the sidebar's, which the browser writes |
| `StartSession` | The session |
| `SetLocale` | The request's locale, from `Panel::locale` or `locale_with` |
| `HandleAppearance` | The light, dark or system theme |
| `HandleInertiaRequests` | The shared props, the asset version and the `noindex, nofollow` head |
| `PageExpired` | A toast, rather than an error page, for an expired CSRF token |
| `Panel::middleware` | Your middleware for the whole panel |

## Assets and probes

Renderer assets live beneath the renderer’s vendor namespace. Liveness is the framework’s `/up`; an enabled panel readiness route performs database and storage inspection and returns no finding details.

## Login and account pages

Authentication and challenge flows use the panel’s outer path. Their typed page registrations determine slugs. Keep typed URLs rather than concatenating tenant path segments.

## The panel's own routes

The panel reserves its built-in route names. A resource or page claiming a reserved name fails the boot check. The [shared route catalogue](../../shared/routes.md) defines methods, responses and query grammar. The MCP server and the HTTP API add their routes when the panel turns them on, outside the browser's session: [Serve an MCP server](../integrations/mcp-server.md#enable-the-server) and [Serve an HTTP API](../integrations/http-api.md#enable-the-api) list them.

## Pages, dashboards and clusters

Schema and custom pages expose typed URL helpers. `url()` targets `Admin`; `url_in::<P>()` selects another panel. Cluster prefixes are included by registration, and the home dashboard uses the panel root.

## A resource's routes

Prefer `Resource::url(ResourcePage::Index)` and the resource’s create, edit and show helpers to handwritten strings. Record keys follow the model’s route-key declaration. Build context-sensitive links within a request or the testing panel’s scope.

```rust,standalone_crate {title="src/admin/links.rs"}
# use app::*;
use halogen::ResourcePage;

use crate::admin::resources::OrderResource;
use crate::models::Order;

pub fn edit_order(order: &Order) -> laravel::Result<String> {
    OrderResource::url(ResourcePage::Edit(&order.number))
}
# fn main() {}
```

## Under a tenant

Select the tenant before constructing URLs. Path tenancy adds its segment; domain tenancy selects its host instead. Parent-record context also shapes nested-resource routes. Foreign parent or tenant records remain outside scope.

## Throttles

Throttle behavior belongs to the endpoint contract. Configure trusted proxies so address-based limits identify clients. The [shared routes](../../shared/routes.md) list endpoint budgets and status behavior.

## A list's query string

Typed test query helpers encode search, sort and filters. Query names use snake_case; record attributes retain database column names. See the [shared query reference](../../shared/query.md) for encoding, clearing filters and saved state.

## Other query strings

Each page family namespaces its own query state, including widget and table state. Preserve these namespaces when creating application links rather than flattening them into list parameters.

## See also

- How-to: [Link to pages and actions](../resources/linking.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
- Explanation: [How a panel handles a request](../concepts/request-lifecycle.md)
