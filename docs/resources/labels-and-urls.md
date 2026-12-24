---
title: Labels & URLs
description: Name a resource and its records, arrange the sidebar and link to the right page, panel or action.
type: how-to
related:
  - panels/navigation
  - resources/listing-records
  - resources/managing-relationships
  - users/tenancy
  - shared/routes
filament: Resource
---

## Introduction

By default, Halogen names a resource after its model. For example, the `User` model gives you a list called **Users** at `/admin/users`.

If your team calls each user a team member, you may change the singular and plural names using :rust[`model_label`]:go[`ModelLabel`]:php[`modelLabel`] and :rust[`plural_model_label`]:go[`PluralModelLabel`]:php[`pluralModelLabel`]. Use :rust[`navigation_label`]:go[`NavigationLabel`]:php[`navigationLabel`] for the sidebar and :rust[`slug`]:go[`Slug`]:php[`slug`] for the URL:

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/1]{meta='title="src/admin/resources/team.rs" preview="A Team list with a searchable Name column showing Olivia Martin and Sam Rivera."'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/admin/team.go#resources/labels-and-urls/1]{meta='title="admin/team.go"'}

::include[../../php/examples/shop/docs/app/Labels/UserResource.php#resources/labels-and-urls/1]{meta='title="app/Admin/UserResource.php"'}

::include[../../php/examples/shop/docs/app/Policies/UserPolicy.php#resources/labels-and-urls/1]{meta='title="app/Policies/UserPolicy.php"'}

The resource uses **team member** for one person and **Team** for the list. The model keeps its name. You may change the labels again without changing the URL.:go[ To read them in your own code, use `Labels()` on the resource. Its `In` method translates them for the current request.]

## Arranging the sidebar

Use :rust[`navigation_group`]:go[`NavigationGroup`]:php[`navigationGroup`] to put related resources together. You may choose the order of the groups using :rust[`navigation_groups`]:go[`NavigationGroups`]:php[`navigationGroups`] on the panel:

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/groups/panel.go#panels/navigation/1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Navigation/Groups/AdminPanelProvider.php#panels/navigation/1]{meta='title="app/Providers/AdminPanelProvider.php"'}

Within a group, :rust[`navigation_sort`]:go[`NavigationSort`]:php[`navigationSort`] puts lower numbers first. To place Categories under Products, register both resources in the same group and set :rust[`navigation_parent_item`]:go[`NavigationParentItem`]:php[`navigationParentItem`] on Categories.

Use :rust[`navigation_icon`]:go[`NavigationIcon`]:php[`navigationIcon`] for the usual icon and :rust[`navigation_active_icon`]:go[`NavigationActiveIcon`]:php[`navigationActiveIcon`] to show an open folder while the user browses categories:

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/3]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/admin/categories.go#resources/labels-and-urls/3]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/app/Navigation/Order/CategoryResource.php#resources/labels-and-urls/3]{meta='title="app/Admin/CategoryResource.php"'}

A user needs permission to list a resource to see its item. If they can open the child but can't open the parent, the child appears on its own.

### Hiding an item

To leave the resource out of the sidebar, :rust[use `navigation = false`]:go[use `WithoutNavigation`]:php[return `false` from `hasNavigation`]. Its routes and [policy checks](../users/policies.md) still apply:

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/hidden]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/queue/panel.go#resources/labels-and-urls/hidden]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Navigation/Order/TagResource.php#resources/labels-and-urls/hidden]{meta='title="app/Admin/TagResource.php"'}

### Sharing a URL prefix

A [cluster](../panels/navigation.md) gives several pages a common path and navigation. For example, you may put Products and Categories under Catalog using :rust[`cluster`]:go[`Cluster`]:php[`cluster`]:

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/clusters-2]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/clusters/admin/products.go#panels/navigation/clusters-2]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Navigation/Cluster/ProductResource.php#panels/navigation/clusters-2]{meta='title="app/Admin/ProductResource.php"'}

### Showing a count

Use :rust[`navigation_badge`]:go[`NavigationBadgeFunc`]:php[`navigationBadge`] :rust[to show a count beside a resource.]:go[to show a count beside a resource.]:php[to show a count beside a resource that implements `HasNavigationBadge`.] The badge loads after the page. Here the badge counts orders waiting to be packed. Start with :rust[`scoped_query`]:go[`ScopedQuery`]:php[`scopedQuery`] to count only the orders this user can reach:

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/4]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/badge/orders.go#resources/labels-and-urls/4]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Navigation/Order/OrderResource.php#resources/labels-and-urls/4]{meta='title="app/Admin/OrderResource.php"'}

Return :rust[`None`]:go[`nil, nil`]:php[`null`] to hide the badge when the queue is empty.

::::rust
For a [nested resource](managing-relationships.md), use `navigation_badge` to count records for the current parent. For example, the **Items** badge on an order counts just that order's lines:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/nested-resources-1]{meta='title="src/admin/resources/order_items.rs"'}
::::

::::go
For a [nested resource](managing-relationships.md), use `ParentNavigationBadgeFunc` to count records for the current parent. For example, the **Items** badge on an order counts just that order's lines:

::include[../../go/examples/shop/docs/resources/relation-managers/nested-resources/admin/order_items.go#resources/relation-managers/nested-resources-1]{meta='title="admin/order_items.go"'}
::::

## Naming individual records [#name-individual-records]

By default, a record's title is its route key, the value that identifies it in a URL. Use :rust[`record_title_attribute`]:go[`RecordTitleAttribute`]:php[`recordTitle`] to show a column such as the team member's name instead, as in the first example.

:::rust
If you need more than one column, use `record_title`. Load any relationships you read in the title using `query`. Here the order number and customer name appear together:

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/5]{meta='title="src/admin/resources/orders.rs" preview="A View page titled Order #10263 for Ethan Carter with the order number below."'}
:::

:::go
If you need more than one column, use `RecordTitleFunc`. Load any relationships you read in the title using `QueryFunc`. Here the order number and customer name appear together:

::include[../../go/examples/shop/docs/resources/labels-and-urls/title/orders.go#resources/labels-and-urls/5]{meta='title="admin/orders.go"'}
:::

### Changing page headings

Use :rust[`page_heading`]:go[`PageHeadingFunc`]:php[`pageHeading`] on the list and Create pages. For Edit and View, :rust[`record_heading`]:go[`RecordHeadingFunc`]:php[`recordHeading`] also receives the record. You may tell the team when orders ship on the list and give a different message on a shipped order:

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/6]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/heading/orders.go#resources/labels-and-urls/6]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Labels/Heading/OrderResource.php#resources/labels-and-urls/6]{meta='title="app/Admin/OrderResource.php"'}

Set only the parts of :rust[`PageHeading`]:go[`schema.PageHeading`]:php[`PageHeading`] you want to change. The title appears in the browser tab and supplies the heading unless you set a separate one. The subheading appears below it. The breadcrumb changes the last item in the trail.

## Registering the same resource twice [#registering-the-same-resource-twice]

Suppose your packing team wants a shortcut to paid orders waiting to be packed. You may keep the usual Orders list and give the queue its own URL at `/admin/packing-queue`.

:::rust
Implement `ResourceConfiguration` and choose a default configuration. Pass its type to `configuration` on the resource. The `query` method limits the queue to orders being processed. Use `configured_table` to keep the status filter on the full list alone.

By default, each registration allows creation. Return `false` from `has_create_page` for the queue. A configuration may also set its own `slug`, `model_label`, `plural_model_label`, `navigation_label`, `navigation_group`, `navigation_icon`, `navigation_sort` and `cluster`. The list's `index_header_actions` and both heading methods also receive the configuration:
:::

:::go
Call `Clone` before changing the slug, labels or query so the Orders list keeps its settings. You may also give the copy its own `Table` and `IndexHeaderActions`. Use `WithoutCreatePage` to remove creation from the queue:
:::

:::php
Extend your resource and give the new class its own slug, labels and query. Your resource can't be `final` then. You may also give the queue its own `table` and `indexHeaderActions`. Return `false` from `hasCreatePage` to remove creation from it:
:::

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/7]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/queue/orders.go#resources/labels-and-urls/7]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Labels/Queue/PackingQueue.php#resources/labels-and-urls/7]{meta='title="app/Admin/PackingQueue.php"'}

:::rust
Register the default with `resource`. Call `OrderResource::with_configuration(OrderList::Packing)` and pass the result to `configured_resource`. Use `configured_url` to link to it in the admin panel or `configured_url_in` to choose another panel:
:::

:::go
Register both resources using `Resources`. Call `IndexURL` on the queue to link to it in the current panel, or `IndexURLIn` to choose another panel:
:::

:::php
Register both resources using `resources`. Links to an order from other parts of the panel open the one you register first. Call `PackingQueue::indexUrl()` to link to the queue:
:::

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/8]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/queue/panel.go#resources/labels-and-urls/8]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Labels/Queue/Snippets.php#resources/labels-and-urls/8]{meta='title="app/Providers/AdminPanelProvider.php"'}

## Linking to a resource [#linking]

A resource's slug names the list. The route key identifies one record. For example, the store uses :rust[`#[model(route_key = "number")]`]:go[`RouteKeyName`]:php[`getRouteKeyName`] to identify orders by number.

These paths start at the panel's URL:

| Page | Path |
|---|---|
| List | `orders` |
| Create | `orders/create` |
| View | `orders/{number}` |
| Edit | `orders/{number}/edit` |

:::rust
Pass `ResourcePage::Index`, `Create`, `View` or `Edit` to `url`. For View and Edit, pass a reference to the route key:
:::

:::go
Use `IndexURL`, `CreateURL`, `ViewURL` or `EditURL`. Pass the record to View and Edit so Halogen can read its route key:
:::

:::php
Use `indexUrl`, `createUrl`, `viewUrl` or `editUrl` on the resource. Pass the record to View and Edit so Halogen can read its route key. The first two also take a query string:
:::

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/routes-2]{meta='title="src/admin/links.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/routes/admin/links.go#resources/labels-and-urls/routes-2]{meta='title="admin/links.go"'}

::include[../../php/examples/shop/docs/app/Labels/OrderLinks.php#resources/labels-and-urls/routes-2]{meta='title="app/Admin/OrderLinks.php"'}

:::rust
The compiler checks the key's type. For example, a product uses its slug, so passing its numeric ID fails:
:::

::include[../../rust/examples/shop/tests/compile_fail/resources/labels-and-urls/link_record_pages_2.rs#resources/labels-and-urls/linking-2]{lang="rust,compile_fail"}

:::rust
```text
error[E0308]: mismatched types
```

Pass `&product.slug` instead.
:::

The destination checks [scope and permission](../users/authorization.md) when someone follows a link. A key outside the scope returns `404`.:rust[ You may use the same URL in a notification:]:go[ You may use the same URL in a notification:]

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/linking-1]{meta='title="src/notifications.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/linking/admin/order_notifications.go#resources/labels-and-urls/linking-1]{meta='title="admin/order_notifications.go"'}

### Choosing a panel

:::rust
By default, `url` builds a link in the `Admin` panel. Use `url_in` with another panel's ID type to choose that panel:
:::

:::go
By default, links use the request's panel. Pass a panel to `IndexURLIn`, `CreateURLIn`, `ViewURLIn` or `EditURLIn` to choose another one:
:::

:::php
These methods link within the panel of the request. To link from elsewhere, such as a queued job or another panel, use the name of the route. It holds the panel's ID and the resource's slug:
:::

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/linking-3]{meta='title="src/admin/links.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/linking/admin/links.go#resources/labels-and-urls/linking-3]{meta='title="admin/links.go"'}

::include[../../php/examples/shop/docs/app/Labels/WarehouseLinks.php#resources/labels-and-urls/linking-3]{meta='title="app/Admin/WarehouseLinks.php"'}

:::rust
A [tenant](../users/tenancy.md) may change the path or the host. A [nested resource](nested-resources.md#linking-from-elsewhere) also needs its parent: pass the parent's route key as the first argument of `url`.
:::

:::go
A [tenant](../users/tenancy.md) may change the path or the host. Outside a request, use the panel's `InTenant` to get a context for the tenant. A [nested resource](nested-resources.md#linking-from-elsewhere) also needs its parent: call `Under` with the parent record first, as in `items.Under(order).IndexURL(ctx)`.
:::

:::php
In a panel with [tenants](../users/tenancy.md), pass the tenant to `route` too, as in `route('halogen.admin.orders.index', ['tenant' => $store])`. A [nested resource](nested-resources.md#linking-from-elsewhere) also needs its parent: pass it as `parent` to `indexUrl` or `createUrl`.
:::

For a [simple resource](listing-records.md#simple-resources), :rust[the helpers link to the list with `?create=1` or `?edit={key}` to open the corresponding modal.]:go[the helpers link to the list with `?create=1` or `?edit={key}` to open the corresponding modal.]:php[the methods link to the list with `?create=1` or `?edit={key}` to open the corresponding modal.]

### Opening an action

:rust[Use `action_url` to open an action's modal.]:go[Use `ActionURL` to open an action's modal.]:php[To open an action's modal, link to the list. Put the action's ID in `action` and the record in `record`.] For example, a link in an email may take the user to the shipping action for one order:

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/linking-4]{meta='title="src/mail/to_ship.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/linking/mail/to_ship.go#resources/labels-and-urls/linking-4]{meta='title="mail/to_ship.go"'}

::include[../../php/examples/shop/docs/mail/OrderToShip.php#resources/labels-and-urls/linking-4]{meta='title="app/Mail/OrderToShip.php"'}

:::php
The ID is the name of the action's class in kebab case, unless you [set another](../actions/index.md#keeping-an-actions-address).
:::

:::rust
If an action needs no input, you may run it directly from a notification using `NotificationAction::run`. For example, the team may ship an order as soon as it's paid:
:::

:::go
If an action needs no input, you may run it directly from a notification using `RunURL`. The resource's `RunURL` builds the URL, and the button's `RunURL` runs the action when the user clicks it. The resource must offer the action:
:::

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results/2]{meta='title="src/payments.rs"'}

::include[../../go/examples/shop/docs/actions/results/payments/payments.go#actions/results/2]{meta='title="payments/payments.go"'}

### Filling in a form from a link [#prefill]

If someone starts an order from a customer page, you already know which customer to select. Use :rust[`create_url_with`]:go[`CreateURL`]:php[`createUrl`] to fill in the customer on Create:

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/linking-5]{meta='title="src/admin/links.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/linking/admin/links.go#resources/labels-and-urls/linking-5]{meta='title="admin/links.go"'}

::include[../../php/examples/shop/docs/app/Labels/NewOrderLinks.php#resources/labels-and-urls/linking-5]{meta='title="app/Admin/NewOrderLinks.php"'}

:::warning
Anyone who sees the URL can read `fill[customer_id]`. Only put values in the URL that you are happy to share. Halogen validates the submitted values when the user saves.
:::

:::php
A link fills in only the fields that the user may write. It never fills in a password, a file or a field that holds a list.
:::

## Registering routes [#routes]

:::rust
Register the panel with your application. Halogen uses `routing().routes()` so it can run its own middleware:
:::

:::go
Register the panel with your application. Halogen uses `app.Bare` so it can run its own middleware:
:::

:::php
The panel's [provider](../panels/index.md) registers its routes. Halogen runs its own middleware on them, so you don't add them to your `web` group.
:::

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/routes-1]{meta='title="src/app.rs"'}

::include[../../go/examples/shop/bootstrap/app.go#resources/labels-and-urls/routes-1]{meta='title="bootstrap/app.go"'}

:::rust
Wrapping the panel in a second Inertia middleware can cause an asset version conflict on every visit. Use `middleware` for all [panel routes](../panels/index.md) and `auth_middleware` for routes behind the login. If guests may read a resource, it runs for them too, without a user. You may set a [language](../panels/languages.md) with `locale` or choose one per request with `locale_with`.
:::

:::go
Wrapping the panel in a second Inertia middleware can cause an asset version conflict on every visit. Use `Middleware` for all [panel routes](../panels/index.md) and `AuthMiddleware` for routes behind the login. If guests may read a resource, it runs for them too, without a user. You may set a [language](../panels/languages.md) with `Locale` or choose one per request with `LocaleFunc`.
:::

### Keeping links stable

Halogen splits capitals at word boundaries and pluralizes the last word of the model name, as Laravel's string helpers do. For example, `OrderItem` gives `order-items` and `HTTPLog` gives `http-logs`.

To keep a path when you rename a model, set the slug explicitly. Use lowercase ASCII letters and digits joined by single hyphens. Halogen refuses duplicate and reserved paths such as :rust[`uploads` and `global-search`]:go[`uploads` and `global-search`]:php[`login` and `lang`].:rust[ You may check tenant slugs with `tenancy::is_reserved_slug`.]:go[ You may check tenant slugs with `tenancy.IsReservedSlug`.]

:::rust
For [pages](../panels/custom-pages.md), set `slug` on a schema page or `SLUG` on a custom page. Link to either with `url` or `url_in`. A cluster's `slug` fixes the shared prefix. Set `#[action(id = "..")]` and `#[widget(name = "..")]` to keep action links and widget names stable.
:::

:::go
Set `Slug` on a [page](../panels/custom-pages.md) or cluster to keep its path. Use `URL` or `URLIn` for a schema page or dashboard, and `PageURL` or `PageURLIn` for a custom page. Set `Name` on the action definition and implement `Name` on the widget to keep their identifiers stable.
:::

See the [route catalogue](../shared/routes.md) for account pages, assets, health checks, HTTP methods and throttles. In the [query string](../shared/records-and-queries.md), `page=2` opens the second page of a resource list. Use `table[page]=2` for an embedded table.

## Available methods

These methods name resources, build links and keep paths stable across the panel.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Labels | `model_label`, `plural_model_label`, `navigation_label` | `ModelLabel`, `PluralModelLabel`, `NavigationLabel`, `Labels` | `modelLabel`, `pluralModelLabel`, `navigationLabel` | Name one record, the list and the sidebar item. |
| Path | `slug` | `Slug` | `slug` | Set a stable URL segment. |
| Groups | `navigation_groups`, `navigation_group` | `NavigationGroups`, `NavigationGroup` | `navigationGroups`, `navigationGroup` | Order groups and choose one. |
| Placement | `navigation_parent_item`, `navigation_sort` | `NavigationParentItem`, `NavigationSort` | `navigationParentItem`, `navigationSort` | Nest or order items. |
| Icons | `navigation_icon`, `navigation_active_icon` | `NavigationIcon`, `NavigationActiveIcon` | `navigationIcon`, `navigationActiveIcon` | Set the usual and active icons. |
| Visibility | `navigation = false` | `WithoutNavigation` | `hasNavigation` | Keep the routes and hide the item. |
| Cluster | `cluster` | `Cluster` | `cluster` | Share a path and navigation. |
| Count | `navigation_badge`, `scoped_query` | `NavigationBadgeFunc`, `ParentNavigationBadgeFunc`, `ScopedQuery` | `navigationBadge`, `scopedQuery` | Count records for the user or parent. |
| Title | `record_title_attribute`, `record_title` | `RecordTitleAttribute`, `RecordTitleFunc` | `recordTitle` | Use a column or compose a title. |
| Scope | `query` | `QueryFunc` | `query` | Load relationships or restrict a registration. |
| Headings | `page_heading`, `record_heading` | `PageHeadingFunc`, `RecordHeadingFunc` |  | Customize the title, heading, subheading and breadcrumb. |
| Configuration | `configuration`, `configured_table`, `has_create_page` | `Clone`, `Table`, `WithoutCreatePage` | `table`, `hasCreatePage` | Vary the list and creation by registration. |
| Registration | `resource`, `with_configuration`, `configured_resource` | `Resources` | `resources` | Register the default and the alternative. |
| Registration links | `configured_url`, `configured_url_in` | `IndexURL`, `IndexURLIn` | `indexUrl` | Link to the queue. |
| Page | `url` | `IndexURL`, `CreateURL`, `ViewURL`, `EditURL` | `indexUrl`, `createUrl`, `viewUrl`, `editUrl` | Build a link to a resource page. |
| [Related records](record-pages.md#linking-to-the-related-records) | `relation_url`, `relation_url_in` | `RelationURL`, `RelationURLIn` | `relationUrl` | Link to a manager's page of a record. |
| Nested page | `url` | `Under` | `parent` | Name the parent when you link to a nested page. |
| Other panel | `url_in` | `IndexURLIn`, `CreateURLIn`, `ViewURLIn`, `EditURLIn` | `route` | Choose the panel explicitly. |
| Action | `action_url`, `NotificationAction::run` | `ActionURL`, `RunURL` | `route` | Open a modal or run an action from a notification. |
| Initial values | `create_url_with` | `CreateURL` | `createUrl` | Fill in a field from the link. |
| Route key | `#[model(route_key = …)]` | `RouteKeyName` | `getRouteKeyName` | Choose the value that identifies a record. |
| Tenant paths | `tenancy::is_reserved_slug` | `tenancy.IsReservedSlug` |  | Check whether a tenant may use a path. |
| Middleware | `middleware`, `auth_middleware` | `Middleware`, `AuthMiddleware` |  | Run middleware on all routes or on those behind the login. |
| Language | `locale`, `locale_with` | `Locale`, `LocaleFunc` |  | Choose the language for the panel or request. |
| Page and cluster paths | `slug`, `SLUG` | `Slug` | `slug` | Fix the path of a page or cluster. |
| Page links | `url`, `url_in` | `URL`, `URLIn`, `PageURL`, `PageURLIn` | `url` | Link to a schema or custom page. |
| Action and widget names | `id`, `name` | `Name` |  | Keep the same identifier through a rename. |
