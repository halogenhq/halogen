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

Put Products and Categories under one **Catalog** link and a shared `/admin/catalog` prefix. Each [resource](../../resources/index.md) keeps its own pages and policy. [Schema pages](../pages/schema-pages.md), [custom pages](../pages/custom-pages.md) and [dashboards](../../widgets/dashboards.md) join the same cluster, whether you register them or a plugin does.

## Declare the cluster

A cluster is a value that its members share. `CatalogCluster` takes the store icon and sort position 2.

::include[../../../go/examples/shop/docs/panels/clusters/admin/catalog_cluster.go#panels/clusters/1]{meta='title="admin/catalog_cluster.go"'}

`halogen.NewCluster("Catalog")` titles the cluster **Catalog** and derives the slug `catalog` from the title by the contract's naming rule. `laravel make:halogen-cluster Catalog` writes the declaration in `admin/catalog_cluster.go` and prints how a member joins it, `.Cluster(CatalogCluster)`.

| Setter | Takes | Default |
|---|---|---|
| `Slug` | Kebab-case path segment | Derived from the title |
| `NavigationLabel` | Words or a catalog's label | The title |
| `NavigationIcon` | `schema.Icon` | None |
| `NavigationGroup` | The group's label | None |
| `NavigationSort` | `int` | After the sorted items |
| `Breadcrumb` | Words or a catalog's label | The title |

A slug holds lowercase ASCII letters and digits, with single dashes between words. A [catalog's label](languages.md#label-your-own-fields-from-a-catalog) reads in the request's locale on every page. The boot refuses a slug that breaks the rule:

```text
halogen: the admin panel's cluster "Catalog" has the slug "Catalog", which isn't in kebab case: set one with Slug, such as "catalog"
```

The cluster's `NavigationGroup` places its item in the sidebar. Its members take no group of their own.

## Assign the members

Give each resource the cluster with its `Cluster`. Products sorts first.

::include[../../../go/examples/shop/docs/panels/clusters/admin/products.go#panels/clusters/2]{meta='title="admin/products.go"'}

Register the members on your panel beside its renderer. The panel adds the cluster with its first registered member. A schema page joins the same way, with `halogen.NewPage[Settings]("Settings", ability).Cluster(CatalogCluster)`.

`/admin/catalog` redirects to the first member the user may open, or answers `403` when they may open none. Products lives at `/admin/catalog/products`, and its URL helpers carry the prefix. **Catalog** stays active on every member page and starts its breadcrumbs.

## Add a custom page or a dashboard

A custom page joins with its registration's `Cluster`. `StockCount` names the `StockCount` component, takes empty props and no query, and checks `policies.ViewAnyProducts` in `Authorize`.

::include[../../../go/examples/shop/docs/panels/clusters/admin/stock_count.go#panels/clusters/3]{meta='title="admin/stock_count.go"'}

`CustomPages(StockCountPage())` serves the page at `/admin/catalog/stock-count`, and its header actions and handlers take the same prefix. The renderer draws the `breadcrumbs` and `subNavigation` props around the custom page's component.

A dashboard joins with its own `Cluster` and opens at `/admin/catalog/<slug>`, with the cluster's breadcrumbs and sub-navigation around its widgets. The home dashboard, whose slug is empty, stays at the panel's root, and the boot refuses one that names a cluster:

```text
halogen: the admin panel's dashboard at "": a home dashboard cannot join a cluster
```

## File a registration in a cluster

A resource or page that a [plugin](../plugins/reference.md) registers is a value that the plugin builds. The plugin takes your cluster with a setter of its own and passes it on to the value's `Cluster`.

::include[../../../go/examples/shop/docs/panels/clusters/plugins/low_stock.go#panels/clusters/4]{meta='title="admin/plugins/low_stock.go"'}

`Plugins((&plugins.LowStock{}).Cluster(CatalogCluster))` files the list under `/admin/catalog/low-stock` and in the cluster's sub-navigation, as if the resource named the cluster itself.

A plugin that lets you choose a cluster or a sidebar group keeps a [`halogen.Placement`](../plugins/reference.md#placement) and hands it to each value's `Placement`. The placement starts from the plugin's own group, and your cluster takes its place: in a cluster, the values take no group. [Register a resource twice](../../resources/labels-and-urls.md#register-a-configured-resource) covers one resource in two places.

## Order the sub-navigation

Members sort by their `NavigationSort`, then by registration order, resources before pages. A user sees the resources whose `ViewAny` allows them and the pages and dashboards whose policy does. A member's `WithoutNavigation` leaves out its item. Its routes stay open.

To put the links above the content of cluster pages and [record pages](../../resources/record-pages.md) alike, set `SubNavigationPosition` on the panel.

::include[../../../go/examples/shop/docs/panels/clusters/subnav/panel.go#panels/clusters/5]{meta='title="admin/panel.go"'}

`schema.SubNavigationPositionStart` is the default, `SubNavigationPositionEnd` puts the links after the content and `SubNavigationPositionTop` above it. Below the large viewport breakpoint, every position shows them as a row above the content.

## Show counts in the cluster

A member's [navigation badge](navigation.md#show-a-count-beside-an-item), such as a resource's `NavigationBadgeFunc`, loads beside its link after the page appears. A user sees counts only for the members they may open. With [broadcasting](../realtime/live-data.md), a write to a member's records refreshes the counts across the cluster.

For a count on **Catalog** itself, place the cluster with `navigation.NewClusterItem` in the panel that registers the clustered `Products()`. Its `BadgeFunc` counts the products in the resource's scope with five or fewer units in stock.

::include[../../../go/examples/shop/docs/panels/clusters/counts/panel.go#panels/clusters/6]{meta='title="admin/panel.go"'}

The function returns a danger badge for a positive count and none for zero. The cluster never adds up its members' badges. The item keeps the cluster's label, icon, group and sort unless it sets its own, and shows only to a user who may open a member. `NavigationFunc` places it the same way, among a builder's items.

## Keep the boundary valid

Nested resources stay under their parent records, and record pages in their record's sub-navigation. A cluster's sub-navigation is one flat list, with each member's own icon and no groups.

The [boot checks](../reference/boot-configuration.md#navigation-and-clusters) refuse these configurations, and the panel's `Register` returns them:

- Two clusters share a slug, a label is empty, or a slug isn't kebab case.
- The home dashboard or a nested resource joins a cluster. The nested resource's parent joins instead.
- A member takes a `NavigationGroup`. Give the group to the cluster instead.
- A clustered resource takes a `NavigationParentItem` or a `NavigationActiveIcon`.
- A sidebar item names a member, or an item outside the cluster nests under one. Name the cluster with `navigation.NewClusterItem`.
- A cluster's item has no registered member.

```text
halogen: the catalog/products resource joins the admin panel's cluster "Catalog" and the navigation group "Sales": a member of a cluster shows in the cluster's sub-navigation, and the cluster's item takes the group, so give the group to the cluster instead
```

Access to Products never grants access to Categories.

## See also

- How-to: [Organize the navigation](navigation.md)
- How-to: [Add pages under a record](../../resources/record-pages.md)
- Reference: [Navigation and cluster boot errors](../reference/boot-configuration.md#navigation-and-clusters)
- How-to: [Keep lists, records and widgets live](../realtime/live-data.md)
- Testing: [Test pages and widgets](../testing/pages-and-widgets.md)
