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

Show stock counts above the product list or a customer's spending below their record. [Widgets](../../widgets/write-a-widget.md) can use the page's context to decide which records to count.

## Register a list summary

Define `StockLevels` and register it in `ProductResource::header_widgets`. The widget starts each query with active products in scope. Low stock means one to nine units. Sold out includes zero and negative stock.

::include[../../../rust/examples/shop/docs/resources-structure/src/widgets.rs#resources/widgets/1]{meta='title="src/admin/resources/products.rs"'}

The three stats appear between the heading and the table. Deferred content lets rows appear first. Choose `eager` when the initial response must include the figures.

## Select resource page kinds

By default, a registration covers List, Edit and View. Call `on` once per page you want to keep.

| Page | Available context |
|---|---|
| `WidgetPage::Index` | Table state through `table_query()` |
| `WidgetPage::Edit` | Route key through `record_key()` |
| `WidgetPage::View` | Route key through `record_key()` |

Excluded pages receive neither the component code nor its data. `page()` identifies the resource page and returns `None` on a dashboard.

## Compute record-specific figures

`CustomerOrders` parses the route key as an `i64` and returns an empty overview if it can't. The two footer stats count orders and sum spending in USD, excluding cancelled orders.

::include[../../../rust/examples/shop/docs/resources-structure/src/widgets.rs#resources/widgets/2]{meta='title="src/admin/resources/customers.rs"'}

The key arrives as text. Keep it as text for a product slug. The page authorizes the customer, but your order query still needs the customer predicate.

## Retain scope and current filters

`Context::scope` applies the registered resource's user and tenant restrictions. Without a registered resource it leaves the builder unchanged. To match a filtered list, also read `table_query()` and account for its search, filters and tab.

## Set audience and refreshes

Import `std::time::Duration` and replace the product resource's header method to poll once a minute for users who can create products.

::include[../../../rust/examples/shop/docs/resources-structure/src/widgets.rs#resources/widgets/3]{meta='title="src/admin/resources/products.rs"'}

`visible_for` checks access before sending schema or data. Responsive hiding alone provides no [access check](../../users-and-access/authorization.md#policies-and-scopes).

Boot rejects the same widget in both header and footer on overlapping pages. Use disjoint page sets to move it between placements. Dashboards reject `on`. Stores reject widget hooks. Nested resources retain the parent context.

Use [widget assertions](../testing/pages-and-widgets.md) on each page, including a user denied the figures.

## See also

- Reference: [Stats widgets](../../widgets/stats.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
