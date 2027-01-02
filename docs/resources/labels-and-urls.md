---
title: Labels & URLs
description: Name a resource and its records, arrange the sidebar and link to the right page, panel or action.
---

## Introduction

By default, Halogen names a resource after its model. The `User` model gives you a list called **Users** at `/admin/users`.

If your team calls each user a team member, you may change the names of one record and of the list using :rust[`model_label`]:go[`ModelLabel`]:php[`modelLabel`] and :rust[`plural_model_label`]:go[`PluralModelLabel`]:php[`pluralModelLabel`]. The :rust[`navigation_label`]:go[`NavigationLabel`]:php[`navigationLabel`] method names the sidebar item, and :rust[`slug`]:go[`Slug`]:php[the `#[Slug]` attribute] sets the address:

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/1]{meta='title="src/admin/resources/team.rs" preview="A Team list with a searchable Name column showing Olivia Martin and Sam Rivera."'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/admin/team.go#resources/labels-and-urls/1]{meta='title="admin/team.go"'}

::include[../../php/examples/shop/docs/app/Labels/UserResource.php#resources/labels-and-urls/1]{meta='title="app/Admin/UserResource.php"'}

::include[../../php/examples/shop/docs/app/Policies/UserPolicy.php#resources/labels-and-urls/1]{meta='title="app/Policies/UserPolicy.php"'}

The model keeps its name. You may change the labels later without changing the address.:go[ To read them in your own code, use `Labels()` on the resource. Its `In` method translates them for the current request.]

## Arranging the sidebar

You may put related resources together using :rust[`navigation_group`]:go[`NavigationGroup`]:php[the `group` of `#[Navigation]`], and choose the order of the groups using :rust[`navigation_groups`]:go[`NavigationGroups`]:php[`navigationGroups`] on the panel:

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/groups/panel.go#panels/navigation/1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Navigation/Groups/AdminPanelProvider.php#panels/navigation/1]{meta='title="app/Providers/AdminPanelProvider.php"'}

Inside a group, :rust[`navigation_sort`]:go[`NavigationSort`]:php[`sort`] puts lower numbers first. To place Categories under Products, register both in the same group and set :rust[`navigation_parent_item`]:go[`NavigationParentItem`]:php[`navigationParentItem`] on Categories.

:rust[`navigation_icon`]:go[`NavigationIcon`]:php[The attribute's `icon`] sets the item's icon, and :rust[`navigation_active_icon`]:go[`NavigationActiveIcon`]:php[`navigationActiveIcon`] another one for while the user is on that page:

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/3]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/admin/categories.go#resources/labels-and-urls/3]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/app/Navigation/Order/CategoryResource.php#resources/labels-and-urls/3]{meta='title="app/Admin/CategoryResource.php"'}

Users only see the item if they may list the resource. If they may open Categories but not Products, Categories appears on its own.

### Hiding an item

To leave the resource out of the sidebar, :rust[use `navigation = false`]:go[use `WithoutNavigation`]:php[return `false` from `hasNavigation`]:

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/hidden]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/queue/panel.go#resources/labels-and-urls/hidden]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Navigation/Order/TagResource.php#resources/labels-and-urls/hidden]{meta='title="app/Admin/TagResource.php"'}

This only hides the link. Anyone who may list the resource can still open its address, so use the [policy](../users/policies.md) to keep people out.

### Sharing a URL prefix

A [cluster](../panels/navigation.md) gives several pages a common address and navigation. Here Products joins the Catalog cluster using :rust[`cluster`]:go[`Cluster`]:php[`cluster`]:

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/clusters-2]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/clusters/admin/products.go#panels/navigation/clusters-2]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Navigation/Cluster/ProductResource.php#panels/navigation/clusters-2]{meta='title="app/Admin/ProductResource.php"'}

### Showing a count

You may use :rust[`navigation_badge`]:go[`NavigationBadgeFunc`]:php[`navigationBadge`] :rust[to show a count beside a resource.]:go[to show a count beside a resource.]:php[to show a count beside a resource that implements `HasNavigationBadge`.] This badge counts the orders waiting to be packed. It starts with :rust[`scoped_query`]:go[`ScopedQuery`]:php[`scopedQuery`], so it only counts orders this user can reach:

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/4]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/badge/orders.go#resources/labels-and-urls/4]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Navigation/Order/OrderResource.php#resources/labels-and-urls/4]{meta='title="app/Admin/OrderResource.php"'}

Return :rust[`None`]:go[`nil, nil`]:php[`null`] to hide the badge when the queue is empty. The badge loads after the page, so a slow count doesn't hold it up.

A nested resource counts the records of the parent that is open. See [showing a count](nested-resources.md#showing-a-count) on a nested resource.

## Naming individual records [#name-individual-records]

By default, a record's title is its route key, the value that identifies it in the address. To show a column instead, such as the team member's name, use :rust[`record_title_attribute`]:go[`RecordTitleAttribute`]:php[`recordTitle`], as in the first example.

:::rust
If one column isn't enough, use `record_title`. Load any relationship you read there using `query`. Here the title has the order number and the customer's name:

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/5]{meta='title="src/admin/resources/orders.rs" preview="A View page titled Order #10263 for Ethan Carter with the order number below."'}
:::

:::go
If one column isn't enough, use `RecordTitleFunc`. Load any relationship you read there using `Scope`. Here the title has the order number and the customer's name:

::include[../../go/examples/shop/docs/resources/labels-and-urls/title/orders.go#resources/labels-and-urls/5]{meta='title="admin/orders.go"'}
:::

:::php
If one column isn't enough, return the title from the `recordTitleUsing` method, which receives the record. The list asks for it on each row, so load any relationship you read there in `query`.
:::

Choose a title that everyone who may open the list may read. Search results, messages and the selects of other forms show it, even if the form hides the column's field from a user.

### Changing page headings

You may change the heading of the list and Create pages using :rust[`page_heading`]:go[`PageHeadingFunc`]:php[`pageHeading`]. For Edit and View, :rust[`record_heading`]:go[`RecordHeadingFunc`]:php[`recordHeading`] also receives the record. This example says on the list when orders ship, and warns your team on the Edit page of a shipped order:

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/6]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/heading/orders.go#resources/labels-and-urls/6]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Labels/Heading/OrderResource.php#resources/labels-and-urls/6]{meta='title="app/Admin/OrderResource.php"'}

Only set the parts of :rust[`PageHeading`]:go[`schema.PageHeading`]:php[`PageHeading`] you want to change:

- The title appears in the browser tab. It's also the heading, unless you set one.
- The subheading appears below the heading.
- The breadcrumb is the last item in the trail.

## Registering the same resource twice [#registering-the-same-resource-twice]

Suppose your packing team wants its own list of paid orders waiting to be packed. You may keep the usual Orders list and register the resource again at `/admin/packing-queue`.

:::rust
Implement `ResourceConfiguration`, choose a default configuration and pass its type to `configuration` on the resource. In this example, `query` limits the queue to orders being processed, and `configured_table` keeps the status filter on the full list only.

Each registration allows creation, unless its `has_create_page` returns `false`. A configuration may also set its own `slug`, `model_label`, `plural_model_label`, `navigation_label`, `navigation_group`, `navigation_icon`, `navigation_sort` and `cluster`. The list's `index_header_actions` and both heading methods receive the configuration too:
:::

:::go
Call `Clone` before you change the slug, labels or query, so the Orders list keeps its own. You may also give the copy its own `Table` and `IndexHeaderActions`. `WithoutCreatePage` removes creation from the queue:
:::

:::php
Extend your resource, which can't be `final` then, and give the new class its own slug, labels and query. It keeps the model. You may also give it its own `table` and `indexHeaderActions`. Returning `false` from `hasCreatePage` removes creation from the queue:
:::

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/7]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/queue/orders.go#resources/labels-and-urls/7]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Labels/Queue/PackingQueue.php#resources/labels-and-urls/7]{meta='title="app/Admin/PackingQueue.php"'}

:::rust
Register the default with `resource`. Pass `OrderResource::with_configuration(OrderList::Packing)` to `configured_resource`. To link to the queue, use `configured_url` in the admin panel or `configured_url_in` for another panel:
:::

:::go
Register both resources using `Resources`. To link to the queue, call its `IndexURL` in the current panel or `IndexURLIn` for another panel:
:::

:::php
Register both resources using `resources`. Links to an order from other parts of the panel open the one you register first. If your panel [discovers its resources](../panels/index.md#adding-pages-to-a-panel), list the default in `resources` too, since the others follow in the order of their names. To link to the queue, call `PackingQueue::indexUrl()`:
:::

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/8]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/queue/panel.go#resources/labels-and-urls/8]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Labels/Queue/Snippets.php#resources/labels-and-urls/8]{meta='title="app/Providers/AdminPanelProvider.php"'}

## Linking to a resource [#linking]

In an address, the resource's slug names the list and the route key identifies one record. The store uses :rust[`#[model(route_key = "number")]`]:go[`RouteKeyName`]:php[`getRouteKeyName`] to identify orders by number. These paths start at the panel's address:

| Page | Path |
|---|---|
| List | `orders` |
| Create | `orders/create` |
| View | `orders/{number}` |
| Edit | `orders/{number}/edit` |

:::rust
To build a link, pass `ResourcePage::Index`, `Create`, `View` or `Edit` to `url`. View and Edit take a reference to the route key:
:::

:::go
To build a link, use `IndexURL`, `CreateURL`, `ViewURL` or `EditURL`. View and Edit take the record:
:::

:::php
To build a link, use `indexUrl`, `createUrl`, `viewUrl` or `editUrl` on the resource. View and Edit take the record. The other two also take a query string:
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

When someone follows a link, the page checks their [scope and permission](../users/authorization.md). A key outside the scope returns `404`.:rust[ You may use the same link in a notification:]:go[ You may use the same link in a notification:]

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/linking-1]{meta='title="src/notifications.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/linking/admin/order_notifications.go#resources/labels-and-urls/linking-1]{meta='title="admin/order_notifications.go"'}

### Linking to a filtered list [#filtered-list]

You may link to a list with a filter or a tab already chosen. :rust[`ListUrl` from `halogen::widgets`]:go[`widgets.NewListURL`]:php[`ListUrl`] builds the address. In this example, the number of products in a category opens the list of those products:

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/filtered-list]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/filtered/categories.go#resources/labels-and-urls/filtered-list]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/app/Labels/Filtered/CategoryResource.php#resources/labels-and-urls/filtered-list]{meta='title="app/Admin/CategoryResource.php"'}

The list needs the filter that the link names. Here it is a [select filter](../tables/filters.md#select-filter) of the relationship, whose name is `category`. For the filter of a column, :rust[pass the column to `filter`, as in `filter(Product::status, "draft")`. For a tab, add `tab("pending")`.]:go[pass the column to `Filter`. For a tab, add `Tab("pending")`.]:php[you may pass the column to `filter` instead of its name. For a tab, add `tab('pending')`.]

The link works wherever a URL does, such as in a [stat](../widgets/stats.md#linking-to-the-records) or [an action](../actions/index.md).

### Choosing a panel

:::rust
By default, `url` links to the `Admin` panel. To choose another one, use `url_in` with that panel's ID type:
:::

:::go
By default, links use the panel of the request. To choose another one, pass it to `IndexURLIn`, `CreateURLIn`, `ViewURLIn` or `EditURLIn`:
:::

:::php
These methods link within the panel of the request. To link from elsewhere, such as a queued job or another panel, use the name of the route. It has the panel's ID and the resource's slug:
:::

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/linking-3]{meta='title="src/admin/links.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/linking/admin/links.go#resources/labels-and-urls/linking-3]{meta='title="admin/links.go"'}

::include[../../php/examples/shop/docs/app/Labels/WarehouseLinks.php#resources/labels-and-urls/linking-3]{meta='title="app/Admin/WarehouseLinks.php"'}

:::rust
A [tenant](../users/tenancy.md) may change the path or the host. Outside a request, call `url` inside the panel's `in_tenant`. A [nested resource](nested-resources.md#linking-from-elsewhere) also needs its parent: pass the parent's route key as the first argument of `url`.
:::

:::go
A [tenant](../users/tenancy.md) may change the path or the host. Outside a request, use the panel's `InTenant` to get a context for the tenant. A [nested resource](nested-resources.md#linking-from-elsewhere) also needs its parent: call `Under` with the parent record first, as in `items.Under(order).IndexURL(ctx)`.
:::

:::php
In a panel with [tenants](../users/tenancy.md), pass the tenant to `route` too, as in `route('halogen.admin.orders.index', ['tenant' => $store])`. A [nested resource](nested-resources.md#linking-from-elsewhere) also needs its parent: pass it as `parent` to `indexUrl` or `createUrl`.
:::

A [simple resource](listing-records.md#simple-resources) has no Create or Edit page, so these links open the list with `?create=1` or `?edit={key}`, which opens the modal.

### Opening an action

:rust[Use `action_url` to open an action's modal.]:go[Use `ActionURL` to open an action's modal.]:php[To open an action's modal, link to the list. Put the action's ID in `action` and the record in `record`.] For example, a link in an email may take the user to the shipping action for one order:

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/linking-4]{meta='title="src/mail/to_ship.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/linking/mail/to_ship.go#resources/labels-and-urls/linking-4]{meta='title="mail/to_ship.go"'}

::include[../../php/examples/shop/docs/mail/OrderToShip.php#resources/labels-and-urls/linking-4]{meta='title="app/Mail/OrderToShip.php"'}

:::php
The ID is the name of the action's class in kebab case, unless you [set another](../actions/index.md#keeping-an-actions-address).
:::

:::rust
If an action needs no input, a notification may run it directly using `NotificationAction::run`. For example, your team may ship an order as soon as it's paid:
:::

:::go
If an action needs no input, a notification may run it directly. Build the address with the resource's `RunURL`, and pass it to the button's `RunURL`. The resource must offer the action. For example, your team may ship an order as soon as it's paid:
:::

:::php
If an action needs no input, a notification may run it directly. Build the address with the resource's `runUrl`, and pass it to the button's `runUrl`. The resource must offer the action. For example, your team may ship an order as soon as it's paid:
:::

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results/2]{meta='title="src/payments.rs"'}

::include[../../go/examples/shop/docs/actions/results/payments/payments.go#actions/results/2]{meta='title="payments/payments.go"'}

::include[../../php/examples/shop/docs/app/Notifications/Messages.php#actions/results/2]{meta='title="app/Notifications/Messages.php"'}

### Filling in a form from a link [#prefill]

If someone starts an order from a customer's page, you already know which customer to select. You may fill in that field on Create using :rust[`create_url_with`]:go[`CreateURL`]:php[`createUrl`]:

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/linking-5]{meta='title="src/admin/links.rs"'}

::include[../../go/examples/shop/docs/resources/labels-and-urls/linking/admin/links.go#resources/labels-and-urls/linking-5]{meta='title="admin/links.go"'}

::include[../../php/examples/shop/docs/app/Labels/NewOrderLinks.php#resources/labels-and-urls/linking-5]{meta='title="app/Admin/NewOrderLinks.php"'}

:::warning
Anyone who sees the link can read the values in it. Only add values that you are happy to share.
:::

Halogen validates the form when the user saves, whatever the link filled in.

:::php
A link only fills in fields that the user may write. It never fills in a password, a file or a field that holds a list.
:::

## Registering routes [#routes]

:::rust
Register the panel with your application. Halogen uses `routing().routes()` so it can run its own middleware:
:::

:::go
Register the panel with your application. Halogen uses `app.Bare` so it can run its own middleware:
:::

:::php
The panel's [provider](../panels/index.md) registers its routes. Halogen runs its own middleware on them, so don't add them to your `web` group.
:::

::include[../../rust/examples/shop/docs/resources-structure/src/labels_and_urls.rs#resources/labels-and-urls/routes-1]{meta='title="src/app.rs"'}

::include[../../go/examples/shop/bootstrap/app.go#resources/labels-and-urls/routes-1]{meta='title="bootstrap/app.go"'}

:::rust
Don't wrap the panel in a second Inertia middleware. The two may disagree on the asset version, and every visit then fails.
:::

:::go
Don't wrap the panel in a second Inertia middleware. The two may disagree on the asset version, and every visit then fails.
:::

To add a middleware of your own, use :rust[`middleware`]:go[`Middleware`]:php[`middleware`] for all [panel routes](../panels/index.md), or :rust[`auth_middleware`]:go[`AuthMiddleware`]:php[`authMiddleware`] for the routes behind the login. If guests may read a resource, the second one runs for them too, without a user.

You may set the panel's [language](../panels/languages.md) with :rust[`locale`]:go[`Locale`]:php[`locale`], or choose one for each request with :rust[`locale_with`]:go[`LocaleFunc`]:php[`localeUsing`].

### Keeping links stable

Halogen makes a slug from the model's name, with the plural that Laravel's string helpers give. For example, `OrderItem` gives `order-items` and `HTTPLog` gives `http-logs`. If you rename the model, the address changes with it.

To keep an address, set the slug yourself. Use lowercase ASCII letters and digits joined by single hyphens. Halogen refuses a slug that another resource uses, or one it needs itself, such as :rust[`uploads` and `global-search`]:go[`uploads` and `global-search`]:php[`login` and `lang`]. To check the slug of a tenant, use :rust[`tenancy::is_reserved_slug`]:go[`tenancy.IsReservedSlug`]:php[the `ReservedSlug` rule].

:::rust
For [pages](../panels/custom-pages.md), set `slug` on a schema page or `SLUG` on a custom page. Link to either with `url` or `url_in`. A cluster's `slug` fixes the shared prefix. Set `#[action(id = "..")]` and `#[widget(name = "..")]` to keep action links and widget names stable.
:::

:::go
Set `Slug` on a [page](../panels/custom-pages.md) or cluster to keep its path. Use `URL` or `URLIn` for a schema page or dashboard, and `PageURL` or `PageURLIn` for a custom page. Set `Name` on the action definition and implement `Name` on the widget to keep their identifiers stable.
:::

:::php
Put `#[Slug]` on a [page](../panels/custom-pages.md) or cluster to keep its path. If the path comes from your configuration, return it from the `slug` method instead. Pass a name to `name` in an action's definition, and return one from a widget's `name` method, to keep their identifiers stable.
:::

See the [route catalogue](../shared/routes.md) for account pages, assets, health checks, HTTP methods and throttles. In the [query string](../shared/records-and-queries.md), `page=2` opens the second page of a list. For a table on another page, use `table[page]=2`.

## Available methods

These methods name resources, build links and keep paths stable across the panel.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Labels | `model_label`, `plural_model_label`, `navigation_label` | `ModelLabel`, `PluralModelLabel`, `NavigationLabel`, `Labels` | `modelLabel`, `pluralModelLabel`, `navigationLabel` | Name one record, the list and the sidebar item. |
| Path | `slug` | `Slug` | `#[Slug]`, `slug` | Set a stable URL segment. |
| Groups | `navigation_groups`, `navigation_group` | `NavigationGroups`, `NavigationGroup` | `navigationGroups`, `#[Navigation]`, `navigationGroup` | Order groups and choose one. |
| Placement | `navigation_parent_item`, `navigation_sort` | `NavigationParentItem`, `NavigationSort` | `navigationParentItem`, `#[Navigation]`, `navigationSort` | Nest or order items. |
| Icons | `navigation_icon`, `navigation_active_icon` | `NavigationIcon`, `NavigationActiveIcon` | `#[Navigation]`, `navigationIcon`, `navigationActiveIcon` | Set the usual and active icons. |
| Visibility | `navigation = false` | `WithoutNavigation` | `hasNavigation` | Keep the routes and hide the item. |
| Cluster | `cluster` | `Cluster` | `cluster` | Share a path and navigation. |
| Count | `navigation_badge`, `scoped_query` | `NavigationBadgeFunc`, `ParentNavigationBadgeFunc`, `ScopedQuery` | `navigationBadge`, `scopedQuery` | Count records for the user or parent. |
| Title | `record_title_attribute`, `record_title` | `RecordTitleAttribute`, `RecordTitleFunc` | `recordTitle`, `recordTitleUsing` | Use a column or compose a title. |
| Scope | `query` | `Scope`, `QueryFunc` | `query` | Load relationships or restrict a registration. |
| Headings | `page_heading`, `record_heading` | `PageHeadingFunc`, `RecordHeadingFunc` | `pageHeading`, `recordHeading` | Customize the title, heading, subheading and breadcrumb. |
| Configuration | `configuration`, `configured_table`, `has_create_page` | `Clone`, `Table`, `WithoutCreatePage` | `table`, `hasCreatePage` | Vary the list and creation by registration. |
| Registration | `resource`, `with_configuration`, `configured_resource` | `Resources` | `resources` | Register the default and the alternative. |
| Registration links | `configured_url`, `configured_url_in` | `IndexURL`, `IndexURLIn` | `indexUrl` | Link to the queue. |
| Page | `url` | `IndexURL`, `CreateURL`, `ViewURL`, `EditURL` | `indexUrl`, `createUrl`, `viewUrl`, `editUrl` | Build a link to a resource page. |
| Filtered list | `ListUrl::new`, `tab`, `filter`, `filter_named`, `url` | `NewListURL`, `Tab`, `Filter`, `FilterNamed`, `URL` | `ListUrl::to`, `tab`, `filter` | Link to a list with a tab or filters chosen. |
| [Related records](record-pages.md#linking-to-the-related-records) | `relation_url`, `relation_url_in` | `RelationURL`, `RelationURLIn` | `relationUrl` | Link to a manager's page of a record. |
| Nested page | `url` | `Under` | `parent` | Name the parent when you link to a nested page. |
| Other panel | `url_in` | `IndexURLIn`, `CreateURLIn`, `ViewURLIn`, `EditURLIn` | `route` | Choose the panel explicitly. |
| Action | `action_url`, `NotificationAction::run` | `ActionURL`, `RunURL` | `route`, `runUrl` | Open a modal or run an action from a notification. |
| Initial values | `create_url_with` | `CreateURL` | `createUrl` | Fill in a field from the link. |
| Route key | `#[model(route_key = …)]` | `RouteKeyName` | `getRouteKeyName` | Choose the value that identifies a record. |
| Tenant paths | `tenancy::is_reserved_slug` | `tenancy.IsReservedSlug` | `ReservedSlug` | Check whether a tenant may use a path. |
| Middleware | `middleware`, `auth_middleware` | `Middleware`, `AuthMiddleware` | `middleware`, `authMiddleware` | Run middleware on all routes or on those behind the login. |
| Language | `locale`, `locale_with` | `Locale`, `LocaleFunc` | `locale`, `localeUsing` | Choose the language for the panel or request. |
| Page and cluster paths | `slug`, `SLUG` | `Slug` | `#[Slug]`, `slug` | Fix the path of a page or cluster. |
| Page links | `url`, `url_in` | `URL`, `URLIn`, `PageURL`, `PageURLIn` | `url` | Link to a schema or custom page. |
| Action and widget names | `id`, `name` | `Name` | `name` | Keep the same identifier through a rename. |
