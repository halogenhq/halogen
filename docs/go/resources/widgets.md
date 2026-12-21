---
title: Add widgets to resource pages
description: Register resource widgets, restrict their pages and users, and query figures within resource and tenant scopes.
type: how-to
related:
  - widgets/write-a-widget
  - widgets/stats
  - resources/pages
  - testing/pages-and-widgets
prerequisites:
  - widgets
filament: Resource widgets
---

Show stock counts above the product list or a customer's spending below their record. A widget is a type whose `Content` method builds its content for the request, as [Write a widget](../../widgets/write-a-widget.md) shows, and its context tells it which page and record it serves.

## Register a list summary

Define `StockLevels` and give it to the resource's `HeaderWidgets`, placed by `widgets.New`. The widget starts each query with the active products in the user's scope. Low stock means one to nine units, and sold out includes zero and negative stock.

::include[../../../go/examples/shop/docs/resources/widgets/admin/products.go#resources/widgets/1]{meta='title="admin/products.go"'}

The three stats appear between the products' heading and their table. Their data is deferred, so the rows appear before the counts finish. `Eager` on the item puts the figures in the page's first response when the page must wait for them. A later call to `HeaderWidgets` or `FooterWidgets` replaces the widgets that an earlier one gave.

## Select resource page kinds

Without `On`, a widget appears on List, Edit and View. `On` takes every page that shows it, each a `widgets.Page`:

| Page | Context |
|---|---|
| `widgets.PageIndex` | `TableQuery()` gives the table's state. |
| `widgets.PageEdit` | `RecordKey()` gives the route key. |
| `widgets.PageView` | `RecordKey()` gives the route key. |

Excluded pages receive neither the widget nor its data. `Context.Page` gives the resource's page and `true`, and `false` on a dashboard. A page that isn't one of the three fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its header widget stock-levels shows on "create", which is no page of a resource: give On widgets.PageIndex, PageEdit or PageView
```

## Compute record-specific figures

`CustomerOrders` parses the route key as an `int64` and returns an empty overview when it can't. Its two footer stats count the customer's orders and sum their spending in USD, leaving cancelled orders out.

::include[../../../go/examples/shop/docs/resources/widgets/admin/customers.go#resources/widgets/2]{meta='title="admin/customers.go"'}

The key arrives as text. Keep it as text for a product's slug. The page authorizes the customer before it loads the widgets, but your order query still needs the customer's predicate.

## Retain scope and current filters

`Context.Scope` applies the user's and the tenant's scope of the model's registered resource to a query, and leaves the query alone for a model with no registered resource. To match a filtered list, also read `TableQuery()`, which gives the list's `schema.TableQuery` and `true` on List, and `false` elsewhere, and account for its search, filters and tab. Access scope and the table's selection are separate restrictions.

## Set audience and refreshes

This resource shows the stock levels to the users whom `CreateProduct` allows, and reloads them every minute.

::include[../../../go/examples/shop/docs/resources/widgets/admin/admin_products.go#resources/widgets/3]{meta='title="admin/products.go"'}

`VisibleFor` checks the ability before the page sends the widget's schema, and again on every reload of its data. It takes an ability of the panel's user type, and one of another type fails the boot. `Poll`, `Cache`, `VisibleFrom`, `PlaceholderHeight` and `ColumnSpan` set the widget's refreshes, its cache, the container size it shows from, its placeholder and its span, as the [widgets package's documentation](https://pkg.go.dev/halogenhq.dev/halogen/widgets#Item) lists. Responsive hiding alone provides no [access check](../../users-and-access/authorization.md#policies-and-scopes).

A widget in both the header and the footer of one page fails the boot. Give each placement its own `On` pages to move a widget between them:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: it shows the stock-levels widget in both its header and its footer on its list: place each on other pages with On
```

A dashboard shows each of its widgets, so a dashboard's widget with `On` fails the boot too:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's dashboard at "": its widget stock-levels is placed on a resource's page with On, but a dashboard shows each of its widgets: leave On to a resource's header and footer widgets
```

Check each page with [the widget assertions](../testing/pages-and-widgets.md), `halogentest.AssertWidgetVisible[W]`, `AssertWidgetHidden[W]` and `StatsOverviewData[W]`, including a user denied the figures.

## See also

- Reference: [Stats widgets](../../widgets/stats.md)
- How-to: [Add a View page](../../resources/pages.md#view-page)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
