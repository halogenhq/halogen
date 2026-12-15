---
title: "Group resources in a cluster"
description: Place related resources, pages and dashboards under one navigation item, URL prefix, breadcrumb and sub-navigation.
type: how-to
related:
  - panels/navigation
  - pages/schema-pages
  - pages/custom-pages
  - widgets/dashboards
  - resources/record-pages
prerequisites:
  - panels
filament: Clusters
---

Put Products and Categories under one **Catalog** link and a shared `/admin/catalog` prefix. Each [resource](../resources/index.md) keeps its own pages and policy. Schema pages, custom pages and dashboards join the same cluster.

## Declare the cluster

Derive `halogen::Cluster` on a unit struct. Its `#[cluster(..)]` attribute gives `CatalogCluster` the store icon and sort position 2.

::include[../../../rust/examples/shop/src/admin/clusters/catalog.rs#panels/clusters/1]{meta='title="src/admin/clusters/catalog.rs"'}

The derive drops the `Cluster` suffix, so the slug is `catalog` and the title **Catalog**. `laravel make:halogen-cluster Catalog` writes the declaration and prints how each kind of member joins it.

| Argument | Value | Default |
|---|---|---|
| `slug` | Kebab-case segment | Derived slug |
| `title` | Words or a catalog key | Derived title |
| `navigation_label` | Words or a catalog key | Title |
| `navigation_icon` | `Icon` | None |
| `navigation_group` | The group's label, as `Department::Sales` | None |
| `navigation_sort` | `i32` | After sorted items |
| `breadcrumb` | Words or a catalog key | Title |

A literal slug uses lowercase ASCII letters and digits, with single hyphens between words. Rust rejects any other literal. A [catalog key](languages.md#label-your-own-fields-from-a-catalog), such as `title = Shop::Catalog`, resolves in the request's locale on every page.

The derive implements the `Cluster` trait. Its `title`, `navigation_label` and `breadcrumb` return a `Label`, its `navigation_group` an `Option<Label>`, and `SLUG`, `NAVIGATION_ICON` and `NAVIGATION_SORT` are constants. A page's own navigation item has the same names and types.

## Assign the members

Import `CatalogCluster` from `crate::admin::clusters`. Both resource declarations set `cluster = CatalogCluster` and bind their form and table to the model's name. Products sorts first. Categories is a simple resource and sorts second.

::include[../../../rust/examples/shop/docs/panels/src/clusters.rs#panels/clusters/2]{meta='title="src/admin/resources/products.rs"'}

Register both resources on your panel beside its renderer. The panel adds the cluster with its first member. A [schema page](../pages/schema-pages.md) joins with the same `cluster` argument on `#[halogen::page]`.

`/admin/catalog` redirects to the first member the user may open, or answers `403` when they may open none. Products lives at `/admin/catalog/products`, and its typed URLs carry the prefix. **Catalog** stays active on every member page and starts its breadcrumbs.

## Add a custom page or a dashboard

A custom page joins through its `PanelPage`: set `CLUSTER` to `Some(ClusterInfo::of::<CatalogCluster>())` beside its user, slug and title. Its `CustomPage` names the `StockCount` component, takes unit props and query, and checks `ProductPolicy::view_any` in `authorize`.

::include[../../../rust/examples/shop/docs/panels/src/clusters.rs#panels/clusters/3]{meta='title="src/admin/pages/stock_count.rs"'}

Register `custom_page::<StockCountPage>()` on the panel. `StockCountPage::url()` gives `/admin/catalog/stock-count`, and the page's header actions and handlers take the same prefix. The renderer draws the `breadcrumbs` and `subNavigation` props around the [custom page's](../pages/custom-pages.md) component.

A [dashboard](../widgets/dashboards.md) sets `CLUSTER` on its `PanelPage` too, with a nonempty `SLUG`. The home dashboard stays at the panel's root.

## File a registration in a cluster

To place a [plugin's](../plugins/reference.md) page, call `page.cluster(ClusterInfo::of::<CatalogCluster>())` inside `page_with` or `custom_page_with`. The registration takes the cluster's prefix and sub-navigation in that panel.

For a resource, return the chosen cluster from [`ResourceConfiguration::cluster`](../resources/labels-and-urls.md#register-a-configured-resource). The plugin's `Placement` stores an `Option<ClusterInfo>` and returns it unchanged.

::include[../../../rust/examples/shop/docs/panels/src/clusters.rs#panels/clusters/4]{meta='title="src/placement.rs"'}

Have the plugin's builder take `cluster::<C: Cluster>()` and store `ClusterInfo::of::<C>()`. Pass the placement to `Resource::with_configuration` when you call `configured_resource`. A cluster that the registration gives overrides the resource's own declaration.

A test reaches the routes of a member placed at registration with `app.halogen().in_cluster::<CatalogCluster>()`.

## Order the sub-navigation

Members sort by `navigation_sort`, then by registration order, resources before pages. A user sees the resources whose `view_any` allows them and the pages whose policy does. A schema page leaves the sub-navigation with `navigation = false`, and a custom page or a dashboard with `SHOULD_REGISTER_NAVIGATION = false` on its `PanelPage`. Its routes stay open.

To put the links above the content of cluster pages and record pages alike, set `sub_navigation_position` on the panel.

::include[../../../rust/examples/shop/docs/panels/src/clusters.rs#panels/clusters/5]{meta='title="src/admin/mod.rs"'}

`Start` is the default, and `End` puts the links after the content. Below the large viewport breakpoint, every position shows them as a row above the content.

## Show counts in the cluster

A member's [navigation badge](navigation.md#show-a-count-beside-an-item) loads beside its link after the page appears. A user sees counts only for the members they may open. With [broadcasting](../realtime/live-data.md), a write to a member's records refreshes the counts across the cluster.

For a count on **Catalog** itself, add a `NavigationItem::cluster` to the panel that registers the clustered `ProductResource`. Its async `badge_with` closure counts the products with five or fewer units in stock.

::include[../../../rust/examples/shop/docs/panels/src/clusters.rs#panels/clusters/6]{meta='title="src/admin/mod.rs"'}

The closure returns a danger badge for a positive count and none for zero. The cluster never adds up its members' badges. The item keeps the cluster's label, icon, group and sort unless it sets its own, and shows only to a user who may open a member. `navigation_with` places it the same way.

## Keep the boundary valid

Nested resources stay under their parent records, and record pages in their record's sub-navigation. A cluster's navigation has one level, with one icon per member, so the macros reject `navigation_parent_item` and `navigation_active_icon` beside `cluster`.

The [boot checks](../reference/boot-configuration.md#navigation-and-clusters) refuse these configurations:

- Two clusters share a slug, a label or breadcrumb is empty, or a route collides with a member's path.
- The home dashboard or a nested resource joins a cluster.
- A member takes a navigation group. Give the group to the cluster instead.
- A sidebar item targets a member directly.
- A cluster's item has no registered member.

Access to Products never grants access to Categories.

## See also

- **How-to** [Organize the navigation](navigation.md)
- **How-to** [Add pages under a record](../resources/record-pages.md)
- **How-to** [Register a configured resource](../resources/labels-and-urls.md#register-a-configured-resource)
- **How-to** [Keep lists, records and widgets live](../realtime/live-data.md)
- **Testing** [Test pages and widgets](../testing/pages-and-widgets.md)
