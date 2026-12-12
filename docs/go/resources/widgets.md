---
title: Add widgets to resource pages
description: Register resource widgets, restrict their pages and users, and query figures within resource and tenant scopes.
type: how-to
related:
  - widgets/write-a-widget
  - widgets/stats
  - resources/list-page
  - testing/pages-and-widgets
prerequisites:
  - widgets
filament: Resource widgets
---

Place contextual summaries above or below a resource's List, Edit and View content.

A widget is a type whose `Content` method builds its content for the request, as [Stats widgets](../widgets/stats.md) and [Chart widgets](../widgets/charts.md) show. [Types, boot checks and request checks](../concepts/type-safety.md) explains which mistakes the panel refuses as it boots and which a request answers.

## Register a list summary

Give the resource's `HeaderWidgets` or `FooterWidgets` the widgets, each as `widgets.New` places it:

::include[../../../go/examples/shop/docs/resources/widgets/admin/products.go#resources/widgets/1]{meta='title="admin/products.go"'}

The stock summary appears between the products' heading and their table. Its data is deferred, so the records display before the counts finish. `Eager` on the item moves the computation into the page's first response when the page must wait for it. A later call to `HeaderWidgets` or `FooterWidgets` replaces the widgets that an earlier one gave.

## Select resource page kinds

Without `On`, a widget appears on Index, Edit and View. `On` takes every page that shows it:

| Page | Context |
|---|---|
| `halogen.WidgetPageIndex` | `TableQuery()` gives the table's state. |
| `halogen.WidgetPageEdit` | `RecordKey()` gives the route key. |
| `halogen.WidgetPageView` | `RecordKey()` gives the route key. |

Excluded pages receive neither the widget nor its data. `Context.Page` gives the resource's page and `true`, and `false` on a dashboard. A page that isn't one of the three fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its header widget stock-levels shows on "create", which is no page of a resource: give On halogen.WidgetPageIndex, WidgetPageEdit or WidgetPageView
```

## Compute record-specific figures

Use the route key to narrow the widget's own query:

::include[../../../go/examples/shop/docs/resources/widgets/admin/customers.go#resources/widgets/2]{meta='title="admin/customers.go"'}

Keys arrive as text: a customer's key parses as an `int64` with `strconv.ParseInt`, while products use slugs. The page authorizes its record before it loads the widgets, but it doesn't narrow the queries that a widget's content makes.

## Retain scope and current filters

`Context.Scope` applies the user's and the tenant's scope of the model's registered resource to a query. A model without a registered resource keeps its query. On Index, also read `TableQuery()` when the figure should match the current search, filters and tab: it gives the list's `schema.TableQuery` and `true` there, and `false` elsewhere. Access scope and the table's selection are separate restrictions.

## Set audience and refreshes

Configure each widget through the setters of its item:

::include[../../../go/examples/shop/docs/resources/widgets/admin/admin_products.go#resources/widgets/3]{meta='title="admin/products.go"'}

`VisibleFor` checks the ability before the page sends the widget's schema, and again on every reload of its data. Its ability is for the panel's user type, and one for another type fails the boot. `Poll`, `Cache`, `VisibleFrom`, `PlaceholderHeight` and `ColumnSpan` set the widget's refreshes, its cache, the container size it shows from, its placeholder and its span, as the [widgets package's documentation](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Item) lists. Responsive hiding alone doesn't authorize content.

A widget in both the header and the footer of one page fails the boot. Use distinct `On` page sets to place it differently on different pages:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: it shows the stock-levels widget in both its header and its footer on its list: place each on other pages with On
```

A dashboard shows each of its widgets, so a dashboard's widget with `On` fails the boot too:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's dashboard at "": its widget stock-levels is placed on a resource's page with On, but a dashboard shows each of its widgets: leave On to a resource's header and footer widgets
```

Check visibility and content from each registered resource page with `halogentest.AssertWidgetVisible[W]`, `AssertWidgetHidden[W]` and `StatsOverviewData[W]`, including a user denied access to the figures.

## See also

- Reference: [Stats widgets](../widgets/stats.md)
- How-to: [Add a View page](view-page.md)
- How-to: [Add tabs to a list](../tables/tabs.md)
- How-to: [Decide who may use a panel](../users-and-access/panel-access.md)
