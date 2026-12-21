---
title: Labels and URLs
description: Name a resource, place it in navigation and build links for the right registration, panel and tenant.
type: how-to
related:
  - resources/definition
  - resources/pages
  - resources/relation-managers
  - shared/routes
  - shared/query
filament: Resource
---

A resource's labels tell people what they can manage, and its slug identifies the resource in URLs.

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/1]{meta='title="src/admin/resources/team.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/admin/team.go#resources/labels-and-urls/1]{meta='title="admin/team.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Names | `model_label`, `plural_model_label`, `navigation_label` | `ModelLabel`, `PluralModelLabel`, `NavigationLabel` | Set singular, plural and navigation text independently. |
| Path | `slug` | `Slug` | Keep a stable kebab-case URL through a model rename. |
| Icons | `navigation_icon`, `navigation_active_icon` | `NavigationIcon`, `NavigationActiveIcon` | Show a different icon while the item is active. |
| Placement | `navigation_group`, `navigation_parent_item`, `navigation_sort` | `NavigationGroup`, `NavigationParentItem`, `NavigationSort` | Group items, place one beneath another and put lower numbers first. |
| Visibility | `navigation` | `WithoutNavigation` | Hide the item and keep its routes. :rust[Set `navigation = false`.] |
| Cluster | `cluster` | `Cluster` | Share a [path prefix and navigation](../rust/panels/clusters.md). |
| Badge | `navigation_badge` | `NavigationBadgeFunc`, `ParentNavigationBadgeFunc` | Count records for the current user or parent. |
| Record title | `record_title_attribute`, `record_title` | `RecordTitleAttribute`, `RecordTitleFunc` | Use a column or compose the title. The route key is the fallback. |
| Headings | `page_heading`, `record_heading` | `PageHeadingFunc`, `RecordHeadingFunc` | Set headings for List and Create or use the record on Edit and View. |

## Arrange navigation

Set group order with :rust[`navigation_groups`]:go[`NavigationGroups`] on the panel. Register the parent item in the panel. A user still needs permission to list the resource. Count only records the user can reach through the [scope](../rust/resources/scoping.md).

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/3]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/admin/categories.go#resources/labels-and-urls/3]{meta='title="admin/categories.go"'}

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/4]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/badge/orders.go#resources/labels-and-urls/4]{meta='title="admin/orders.go"'}

## Name individual records

Load related data in the query before reading it in a title. Set :rust[`PageHeading`]:go[`schema.PageHeading`] fields individually. The browser title also supplies the heading unless you override it. Set the subheading and final breadcrumb separately.

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/5]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/title/orders.go#resources/labels-and-urls/5]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/6]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/heading/orders.go#resources/labels-and-urls/6]{meta='title="admin/orders.go"'}

## Register a configured resource

Give the packing team a filtered list under its own slug. Keep the full list for the rest of the work.

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/7]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/queue/orders.go#resources/labels-and-urls/7]{meta='title="admin/orders.go"'}

:::rust
Implement `ResourceConfiguration` with a default value. Override `has_create_page` to remove creation. The registration supplies its configuration to `query`, `configured_table`, `index_header_actions` and the heading hooks. Register alternatives with `configured_resource` and `with_configuration`. Link with `configured_url` or `configured_url_in`.
:::

:::go
Use `Clone` before changing the slug, query, table or header actions. Remove creation with `WithoutCreatePage`. Register both values with `Resources` and build URLs from the intended value.
:::

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/8]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/queue/panel.go#resources/labels-and-urls/8]{meta='title="admin/panel.go"'}

## Links to pages and actions [#linking]

Use a typed link in a notification. Visiting the URL checks scope and policy again.

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/linking-1]{meta='title="src/notifications.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/linking/admin/order_notifications.go#resources/labels-and-urls/linking-1]{meta='title="admin/order_notifications.go"'}

:::rust
Pass `ResourcePage::Index`, `Create`, `Edit` or `View` to `url`. A product's key is its slug. Passing its numeric ID fails to compile.
:::

::include[../../rust/examples/shop/tests/compile_fail/resources/labels-and-urls/link_record_pages_2.rs#resources/labels-and-urls/linking-2]{lang="rust,compile_fail"}

:::rust
```text
error[E0308]: mismatched types
```

Pass `&product.slug`. Select another panel with `url_in`.
:::

:::go
Use `IndexURL`, `CreateURL`, `EditURL` or `ViewURL`. Pass the record to Edit and View so the helper reads its route key. To name another panel, use `IndexURLIn`, `CreateURLIn`, `EditURLIn` or `ViewURLIn`. Outside a request, enter a tenant with the panel's `InTenant`.
:::

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/linking-3]{meta='title="src/admin/links.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/linking/admin/links.go#resources/labels-and-urls/linking-3]{meta='title="admin/links.go"'}

### Open an action

:rust[`action_url`]:go[`ActionURL`] opens the action's modal. To run an action with no input directly from a notification, use :rust[`NotificationAction::run`]:go[`RunURL`].

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/linking-4]{meta='title="src/mail/to_ship.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/linking/mail/to_ship.go#resources/labels-and-urls/linking-4]{meta='title="mail/to_ship.go"'}

### Prefill a form

Use :rust[`create_url_with`]:go[`CreateURL`] for an initial value. Anyone who sees the URL can read `fill[customer_id]`. The server still validates the submitted value.

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/linking-5]{meta='title="src/admin/links.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/linking/admin/links.go#resources/labels-and-urls/linking-5]{meta='title="admin/links.go"'}

## Routes and typed URLs [#routes]

Register the panel with the application. Halogen uses :rust[`routing().routes()`]:go[`app.Bare`] for its own [middleware stack](../rust/panels/middleware.md). Wrapping it in another Inertia middleware can cause an asset version conflict on every visit.

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/routes-1]{meta='title="src/app.rs"'}

::include[../../go/examples/shop/bootstrap/app.go#resources/labels-and-urls/routes-1]{meta='title="bootstrap/app.go"'}

Use :rust[`middleware`]:go[`Middleware`] for panel routes and :rust[`auth_middleware`]:go[`AuthMiddleware`] for protected routes. Set the language with :rust[`locale`]:go[`Locale`] or resolve it with :rust[`locale_with`]:go[`LocaleFunc`].

### Choose a path

Use lowercase ASCII letters and digits joined by single hyphens. The naming rule splits capitals at word boundaries and pluralizes the final word of a model name. `OrderItem` gives `order-items` and `HTTPLog` gives `http-logs`. Boot checks reject duplicate and reserved paths such as `uploads` and `global-search`. Check tenant slugs with :rust[`tenancy::is_reserved_slug`]:go[`tenancy.IsReservedSlug`].

The route key identifies a record. Shop uses :rust[`#[model(route_key = "number")]`]:go[`RouteKeyName`] for orders. An unreachable key returns `404`.

| Destination | Path under the panel |
|---|---|
| List | `orders` |
| Create | `orders/create` |
| View | `orders/{number}` |
| Edit | `orders/{number}/edit` |

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/routes-2]{meta='title="src/admin/links.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/routes/admin/links.go#resources/labels-and-urls/routes-2]{meta='title="admin/links.go"'}

A tenant can change the path or host. [Nested resources](relation-managers.md#nested-resources) also need the parent record. [Simple resources](pages.md#simple-resources) use `?create=1` and `?edit={key}` on the list.

### Keep links stable through renames

| Option | Rust | Go | Does |
|---|---|---|---|
| Page | `slug`, `SLUG` | `Slug` | Name the path of a schema or custom page. |
| Cluster | `slug` | `Slug` | Fix the shared prefix. |
| Action | `id` | `Name` | Keep links to an action working. |
| Widget | `name` | `Name` | Keep the widget's identifier. |

:::rust
Use `url` or `url_in` for schema and custom pages. Set explicit identifiers with `#[action(id = "..")]` or `#[widget(name = "..")]` on the corresponding derive.
:::

:::go
For a schema page or dashboard, call `URL` or `URLIn`. For a custom page use `PageURL` or `PageURLIn`. Set the action name on its definition and implement `Name` on the widget.
:::

See the [route catalogue](../shared/routes.md) for account pages, assets, health checks, HTTP methods and throttles. In the [query string](../shared/query.md), `page=2` pages a resource list and `table[page]=2` pages an embedded table.
