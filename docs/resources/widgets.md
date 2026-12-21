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

Show stock levels above the product list or a customer's spending below their record. The [widget](../widgets/write-a-widget.md) receives the table query on List and the record key on Edit and View.

## Register a list summary

Register `StockLevels` with :rust[`ProductResource::header_widgets`]:go[`HeaderWidgets`] on the product resource. The three counts cover active products. Low stock means one to nine units. Sold out includes zero and negative stock.

::include[../../rust/examples/shop/docs/resources-structure/src/widgets.rs#resources/widgets/1]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/widgets/admin/products.go#resources/widgets/1]{meta='title="admin/products.go"'}

The table can load before the counts. Use :rust[`eager`]:go[`Eager`] to include the figures in the first response.

## Select resource page kinds

By default, a header or footer widget appears on all three pages. :rust[Call `on` once for each page you want.]:go[Pass the pages you want to `On`.] Other pages receive neither the widget nor its data.

| Page | Placement | Context |
|---|---|---|
| List | :rust[`WidgetPage::Index`]:go[`widgets.PageIndex`] | :rust[`table_query()`]:go[`TableQuery()`] |
| Edit | :rust[`WidgetPage::Edit`]:go[`widgets.PageEdit`] | :rust[`record_key()`]:go[`RecordKey()`] |
| View | :rust[`WidgetPage::View`]:go[`widgets.PageView`] | :rust[`record_key()`]:go[`RecordKey()`] |

To move a widget from the header on List to the footer on Edit and View, specify the pages for both placements. The panel refuses to boot if they overlap or if a dashboard widget specifies resource pages.

## Compute record-specific figures

Register `CustomerOrders` with :rust[`footer_widgets`]:go[`FooterWidgets`]. It counts the customer's orders and sums their spending in USD, excluding cancelled orders.

::include[../../rust/examples/shop/docs/resources-structure/src/widgets.rs#resources/widgets/2]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/widgets/admin/customers.go#resources/widgets/2]{meta='title="admin/customers.go"'}

The route key arrives as text. Keep a slug as text. For a customer ID, parse the key as an :rust[`i64`]:go[`int64`] and return an empty overview if parsing fails. The page checks access to the customer. Your query still needs to filter orders by `customer_id`.

## Retain scope and current filters

Use :rust[`Context::scope`]:go[`Context.Scope`] to apply the registered resource's [user and tenant restrictions](../users-and-access/authorization.md#scoping). On a nested resource's page, this keeps its records under the current parent. A model without a registered resource keeps its original query.

The counts include all active products in scope. To match the filtered list, read :rust[`table_query()`]:go[`TableQuery()`] and apply its search, filters and active tab to each count.

## Set audience and refreshes

Show stock levels only to users who can create products and refresh the figures every minute.

:::rust
Import `std::time::Duration` and replace the product resource's `header_widgets` method.
:::

:::go
Calling `HeaderWidgets` again replaces the earlier registration.
:::

::include[../../rust/examples/shop/docs/resources-structure/src/widgets.rs#resources/widgets/3]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/widgets/admin/admin_products.go#resources/widgets/3]{meta='title="admin/products.go"'}

:rust[`visible_for`]:go[`VisibleFor`] checks the ability before sending the widget's schema or data. Hiding a widget on narrow screens leaves access unchanged. Use [widget assertions](../rust/testing/pages-and-widgets.md#open-a-dashboard-and-read-its-widgets) to check each page with users who have and lack the ability.
