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

Put Products and Categories under one **Catalog** link and a shared `/admin/catalog` prefix. Each [resource](../resources/index.md) keeps its own pages and policy. You can include schema pages, custom pages and dashboards in the same cluster.

## Declare the cluster

Declare `CatalogCluster` as a unit struct. The macro sets the store icon and gives the cluster sort position 2.

::include[../../../rust/examples/shop/src/admin/clusters/catalog.rs#panels/clusters/1]{meta='title="src/admin/clusters/catalog.rs"'}

The macro drops the `Cluster` suffix and derives the slug `catalog` and title **Catalog**. To generate the declaration and joining instructions, run `laravel make:halogen-cluster Catalog`.

| Argument | Value | Default |
|---|---|---|
| `slug` | Kebab-case segment | Derived slug |
| `title` | Text | Derived title |
| `navigation_label` | Text | Title |
| `navigation_icon` | `Icon` | None |
| `navigation_group` | Typed group | None |
| `navigation_sort` | `i32` | After sorted items |
| `breadcrumb` | Text | Title |

A literal slug must use lowercase ASCII letters and digits separated into words by single hyphens. Rust rejects invalid literals.

## Assign the members

Import `CatalogCluster` from `crate::admin::clusters`. Both resource declarations set `cluster = CatalogCluster` and bind their form and table to the model's name. Products sorts first. Categories uses a simple resource and sorts second.

::include[../../../rust/examples/shop/src/docs/panels/clusters.rs#panels/clusters/2]{meta='title="src/admin/resources/products.rs"'}

Copy the two resource registrations into your panel alongside its renderer. The panel discovers the cluster through its members. A [schema page](../pages/schema-pages.md) joins with the same `cluster` argument on `#[halogen::page]`.

Opening `/admin/catalog` redirects to the first accessible member or returns `403` if none qualify. Products lives at `/admin/catalog/products`. Typed URLs include the prefix. **Catalog** stays active across member pages and starts their breadcrumb trails.

## Add a custom page or a dashboard

Set `CustomPage::CLUSTER` to `Some(ClusterInfo::of::<CatalogCluster>())`. The `StockCountPage` implementation names the `StockCount` component, uses unit types for props and query, and checks `ProductPolicy::view_any` in `authorize`.

::include[../../../rust/examples/shop/src/docs/panels/clusters.rs#panels/clusters/3]{meta='title="src/admin/pages/stock_count.rs"'}

Register `custom_page::<StockCountPage>()` on the panel. `StockCountPage::url()` points to `/admin/catalog/stock-count`. Header actions and handlers use the same prefix. The renderer draws `breadcrumbs` and `subNavigation` around the component. A [custom page](../pages/custom-pages.md) can supply its own breadcrumbs through `layout`.

For a [dashboard](../widgets/dashboards.md), set `CLUSTER` alongside a nonempty `SLUG` on its `PanelPage`. The home dashboard stays at the panel root.

## File a registration in a cluster

To place a [plugin's](../plugins/reference.md) page, call `page.cluster(ClusterInfo::of::<CatalogCluster>())` inside `page_with` or `custom_page_with`. This gives the registration the cluster's prefix and sub-navigation.

For a resource, return the chosen cluster from [`ResourceConfiguration::cluster`](../resources/labels-and-urls.md#register-a-configured-resource). The plugin's `Placement` stores an `Option<ClusterInfo>` and returns it unchanged.

::include[../../../rust/examples/shop/src/docs/panels/clusters.rs#panels/clusters/4]{meta='title="src/placement.rs"'}

Have the plugin builder accept `cluster::<C: Cluster>()` and store `ClusterInfo::of::<C>()`. Pass the placement to `Resource::with_configuration` when calling `configured_resource`. A supplied cluster overrides the resource's declaration.

For members assigned at registration, target the clustered routes in tests with `app.halogen().in_cluster::<CatalogCluster>()`.

## Order the sub-navigation

Members sort by `navigation_sort`, then registration order, with resources before pages. Users see resources allowed by `view_any` and pages allowed by their policies. Hide a link with `navigation = false` or, on custom pages and dashboards, `SHOULD_REGISTER_NAVIGATION = false`. The routes remain available.

To put links above the content on both cluster and record pages, add `sub_navigation_position` to your panel builder.

::include[../../../rust/examples/shop/src/docs/panels/clusters.rs#panels/clusters/5]{meta='title="src/admin/mod.rs"'}

`Start` is the default. `End` puts the links after the content. Below the large viewport breakpoint, all three positions use a row above the content.

## Show counts in the cluster

A member's [navigation badge](navigation.md#show-a-count-beside-an-item) loads beside its link after the page appears. Users see counts only for accessible members. With [broadcasting](../realtime/live-data.md), member writes refresh counts throughout the cluster.

For a count on **Catalog** itself, use the clustered `ProductResource` defined above. Add a `NavigationItem::cluster` to the same panel. Its async `badge_with` closure counts products with five or fewer units in stock.

::include[../../../rust/examples/shop/src/docs/panels/clusters.rs#panels/clusters/6]{meta='title="src/admin/mod.rs"'}

The callback returns a danger badge only for a positive count. The cluster never sums member badges. It keeps its own label, icon, group and sort unless you override them. Users need access to at least one member to see the item and badge. You can also place it in `navigation_with`.

## Keep the boundary valid

Keep nested resources under their parent records and record pages in their record's sub-navigation. Cluster navigation has one level and a single icon per member. The macros reject `navigation_parent_item` and `navigation_active_icon` alongside `cluster`.

The [boot checks](../reference/boot-configuration.md#navigation-and-clusters) reject these configurations.

- Two clusters share a slug, a label or breadcrumb is empty, or a route collides with a member path.
- A home dashboard or nested resource joins a cluster.
- A member takes a navigation group. Assign the group to the cluster instead.
- A sidebar item targets a member directly.
- A cluster item has no registered member.

Access to Products alone never grants access to Categories.

## See also

- **How-to** [Organize the navigation](navigation.md)
- **How-to** [Add pages under a record](../resources/record-pages.md)
- **How-to** [Register a configured resource](../resources/labels-and-urls.md#register-a-configured-resource)
- **How-to** [Keep lists, records and widgets live](../realtime/live-data.md)
- **Testing** [Test pages and widgets](../testing/pages-and-widgets.md)
