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

Group the catalog's work beneath one Catalog item while each member keeps its own policy and pages. The members are registered [resources](../resources/index.md), schema pages, [custom pages](../pages/custom-pages.md) and [dashboards](../widgets/dashboards.md), your own or a plugin's.

## Declare the cluster

The cluster is a value that its members share:

::include[../../../go/examples/shop/docs/panels/clusters/admin/catalog_cluster.go#panels/clusters/1]{meta='title="admin/catalog_cluster.go"'}

`halogen.NewCluster("Catalog")` titles the cluster **Catalog** and derives the slug `catalog` from the title by the contract's naming rule. Its setters replace those defaults and place its item:

| Setter | Takes | Default |
|---|---|---|
| `Slug` | Kebab-case path segment | Derived from the title |
| `NavigationLabel` | Words or a catalog's label | The title |
| `NavigationIcon` | `schema.Icon` | None |
| `NavigationGroup` | A group's label | None |
| `NavigationSort` | `int` | After the sorted items |
| `Breadcrumb` | Words or a catalog's label | The title |

`laravel make:halogen-cluster Catalog` writes the declaration in `admin/catalog_cluster.go` and prints how a member joins it, `.Cluster(CatalogCluster)`. A cluster's slug holds lowercase ASCII letters and digits joined by single dashes, and the boot refuses one that breaks the rule:

```text
halogen: the admin panel's cluster "Catalog" has the slug "Catalog", which isn't in kebab case: set one with Slug, such as "catalog"
```

## Assign the members

Give each resource and schema page the cluster with its `Cluster`:

::include[../../../go/examples/shop/docs/panels/clusters/admin/products.go#panels/clusters/2]{meta='title="admin/products.go"'}

A schema page joins the same way, with `halogen.NewPage[Settings, models.User]("Settings", ability).Cluster(CatalogCluster)`. The panel registers a cluster when one of its registered members joins it. It serves Products at `/admin/catalog/products`, and the URL helpers carry the prefix. Opening `/admin/catalog` redirects to the first member that the user may open, or answers `403` when they may open none. The sidebar shows one **Catalog** item, active on every member's page, and each member's page starts its breadcrumbs with **Catalog**.

## Add a custom page or a dashboard

A [custom page](../pages/custom-pages.md) joins with its registration's `Cluster`:

::include[../../../go/examples/shop/docs/panels/clusters/admin/stock_count.go#panels/clusters/3]{meta='title="admin/stock_count.go"'}

`CustomPages(StockCountPage())` serves the page at `/admin/catalog/stock-count`, where its header actions and handlers answer too. The page's props carry the cluster's `breadcrumbs` and `subNavigation`, which the renderer draws around your component.

A [dashboard](../widgets/dashboards.md) joins with its own `Cluster`, and opens at `/admin/catalog/<slug>` with the cluster's breadcrumbs and sub-navigation around its widgets. The home dashboard, whose slug is empty, lives at the panel's own path and joins no cluster: the boot refuses one that names a cluster.

```text
halogen: the admin panel's dashboard at "": a home dashboard cannot join a cluster
```

## File a registration in a cluster

A resource or page that a [plugin](../plugins/reference.md) registers is a value that the plugin builds, so the plugin takes your cluster with a setter of its own and passes it on to the value's `Cluster`:

::include[../../../go/examples/shop/docs/panels/clusters/plugins/low_stock.go#panels/clusters/4]{meta='title="admin/plugins/low_stock.go"'}

`Plugins((&plugins.LowStock{}).Cluster(CatalogCluster))` files the list under `/admin/catalog/low-stock` and in the cluster's sub-navigation, as if the resource named the cluster itself. A plugin places its values outside a cluster the same way, with the setters that pass on a `NavigationGroup`, a `NavigationIcon` and a `NavigationSort`.

## Order the sub-navigation

Members sort by their navigation sort, then in the panel's order, resources before pages. The sub-navigation lists the resources whose `ViewAny` allows the user and the pages and dashboards whose policy does. A member's `WithoutNavigation` leaves out its item and keeps its routes.

Set where the sub-navigation shows, for clusters and record pages alike:

::include[../../../go/examples/shop/docs/panels/clusters/subnav/panel.go#panels/clusters/5]{meta='title="admin/panel.go"'}

`schema.SubNavigationPositionStart` is the default; `SubNavigationPositionEnd` places it after the content and `SubNavigationPositionTop` above it. Below the large viewport breakpoint all three draw a row above the content.

## Show counts in the cluster

A member's [navigation badge](navigation.md#show-a-count-beside-an-item), such as a resource's `NavigationBadgeFunc`, shows beside its item in the cluster's sub-navigation. The badges load after the page shows, so a slow count never holds up the visit, and a user sees the badges of the members they may open alone. In a panel that [broadcasts](../realtime/live-data.md), a write of a member resource's records reloads them on every page of the cluster, as it reloads the sidebar's badges.

The cluster's own item takes a badge of its own when the panel places it with `navigation.NewClusterItem`:

::include[../../../go/examples/shop/docs/panels/clusters/counts/panel.go#panels/clusters/6]{meta='title="admin/panel.go"'}

The item keeps the cluster's label, icon, group and sort unless it sets its own, and shows to the users who may open one of the members. Its badge counts what you count: the cluster adds up none of its members' badges. A user who opens no member sees neither the item nor its badge. `NavigationFunc` places a cluster the same way, with `navigation.NewClusterItem[models.User](CatalogCluster)` among a builder's items.

## Keep the boundary valid

A nested resource lives below its parent record, and a record page in its record's sub-navigation, so neither joins a cluster. A cluster doesn't combine its members' policies: access to Products grants no access to Categories. The boot refuses:

- two clusters at one slug, an empty label and a slug that isn't kebab case;
- the home dashboard in a cluster;
- a nested resource in a cluster, whose parent joins it instead.

```text
halogen: the admin panel's clusters "Catalog" and "Catalog" share the slug "catalog": give one another
```

[Panel and integration boot errors](../reference/boot-configuration.md#navigation-and-clusters) lists each message.

## See also

- How-to: [Organize the navigation](navigation.md)
- Reference: [Plugin registration and lifecycle](../plugins/reference.md)
- How-to: [Keep lists, records and widgets live](../realtime/live-data.md)
- How-to: [Build a dashboard](../widgets/dashboards.md)
- Explanation: [Testing a panel](../testing/index.md)
