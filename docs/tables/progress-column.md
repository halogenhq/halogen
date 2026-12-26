---
title: Progress Column
description: Compare a number with a target and change the bar's color as it fills.
type: reference
related:
  - tables/columns
  - tables/relationship-columns
  - tables/text-column
api:
  rust: halogen::table::ProgressColumn
  go: halogenhq.dev/halogen/table.ProgressColumn
  php: Halogen\Table\ProgressColumn
---

## Introduction

A progress column shows a number beside a bar. For example, if a shelf holds 100 units, pass the stock to :rust[`ProgressColumn::new`]:go[`table.NewProgressColumn`]:php[`ProgressColumn::make`] and the capacity to :rust[`max_value`]:go[`MaxValue`]:php[`maxValue`]:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/progress_column.rs#tables/icon-column/progress-column-1]{meta='preview="A sortable Stock column with a quarter-full bar for 25 of 100 and a longer bar for 64 of 100."'}

::include[../../go/examples/shop/docs/tables/icon-column/progress-column/admin/resource.go#tables/icon-column/progress-column-1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Tables/ProgressColumn/ProductResource.php#tables/icon-column/progress-column-1]{meta='title="app/Admin/ProductResource.php"'}

:::go
The field must hold a number. If it doesn't, Halogen reports an error when the panel registers.
:::

:::php
The column must hold a number. If it doesn't, the panel fails to start.
:::

If you have 110 units, the bar is full and the text still reads **110 of 100**. [Sorting](columns.md#sorting-and-searching) uses the actual number, even when each row has a different maximum.

## Choosing a maximum

Every progress column needs a maximum. If you use the same number for every row, it must be greater than zero.

### Using another field

To compare a sale price with the regular price, pass the regular price to :rust[`max`]:go[`Max`]:php[`max`]. If there's no sale price, you may show a message using :rust[`placeholder`]:go[`Placeholder`]:php[`placeholder`]:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/progress_column.rs#tables/icon-column/progress-column-3]{meta='preview="A Sale price column with 199 of 249 and Not on sale for the second product."'}

::include[../../go/examples/shop/docs/tables/icon-column/progress-column/admin/stock.go#tables/icon-column/progress-column-3]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/progress-column.php#tables/icon-column/progress-column-3]{meta='title="app/Admin/ProductResource.php"'}

If the maximum is missing or zero, or if the user may not see it, the cell shows the value alone.

### Calculating the maximum

If the maximum depends on the record, use :rust[`max_with`]:go[`MaxFunc`]:php[`maxUsing`]. In this example, the warehouse keeps a minimum and a maximum stock level for each product. The function runs on the server and returns the second number:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/progress_column.rs#tables/icon-column/progress-column-4]{meta='preview="A Stock column showing 25 of 60 for one product and 64 of 120 for another."'}

::include[../../go/examples/shop/docs/tables/icon-column/progress-column/admin/stock.go#tables/icon-column/progress-column-4]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/progress-column.php#tables/icon-column/progress-column-4]{meta='title="app/Admin/ProductResource.php"'}

To show the number without a bar, return :rust[`None`]:go[`0`]:php[`null`].

:::warning
Everyone who sees the column can read the maximum. If you calculate it from a private value, [restrict the column](columns.md#restricting-access-to-a-column).
:::

## Changing the bar's color [#thresholds]

By default, a bar uses the primary color and changes to the success color when it's full. You may set the starting color using :rust[`color`]:go[`Color`]:php[`color`] and change it at certain percentages using :rust[`thresholds`]:go[`Thresholds`]:php[`thresholds`].

In this example, the bar starts red, turns amber at 20% and green at 50%:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/progress_column.rs#tables/icon-column/progress-column-5]{meta='preview="A Stock column with an amber bar beside 25 of 100 and a green bar beside 64 of 100."'}

::include[../../go/examples/shop/docs/tables/icon-column/progress-column/admin/stock.go#tables/icon-column/progress-column-5]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/progress-column.php#tables/icon-column/progress-column-5]{meta='title="app/Admin/ProductResource.php"'}

Halogen uses the highest threshold the value reaches. If you give the same percentage two colors, the last one wins.

:::go
Each `table.ProgressThreshold` pairs a percentage with the color to use from that point on.
:::

### Warning when a value gets too high

Sometimes a full bar is bad news. If a product's cost reaches its selling price, you earn nothing from it. In that case, use :rust[`lower_is_better`]:go[`LowerIsBetter`]:php[`lowerIsBetter`]. The bar shows a warning from 75% and the danger color from 100%:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/progress_column.rs#tables/icon-column/progress-column-6]{meta='preview="An amber bar for a cost of 80 out of 100, a full red bar for 110 out of 100 and No cost yet for a missing cost."'}

::include[../../go/examples/shop/docs/tables/icon-column/progress-column/admin/stock.go#tables/icon-column/progress-column-6]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/progress-column.php#tables/icon-column/progress-column-6]{meta='title="app/Admin/ProductResource.php"'}

If only some users may [see product costs](columns.md#restricting-access-to-a-column), apply the same policy to this column.

## Explaining a value

You may add a line below the bar using :rust[`description_with`]:go[`DescriptionFunc`]:php[`descriptionUsing`]. Here, only products with fewer than 30 units get a reminder:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/progress_column.rs#tables/icon-column/progress-column-7]{meta='preview="A Stock column with Running low under the bar of 25 of 100, and no text under the bar of 64 of 100."'}

::include[../../go/examples/shop/docs/tables/icon-column/progress-column/admin/stock.go#tables/icon-column/progress-column-7]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/progress-column.php#tables/icon-column/progress-column-7]{meta='title="app/Admin/ProductResource.php"'}

To show text on hover or focus, use :rust[`tooltip_with`]:go[`TooltipFunc`]:php[`tooltipUsing`]:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/progress_column.rs#tables/progress-column/tooltip]

::include[../../go/examples/shop/docs/tables/icon-column/progress-column/admin/stock.go#tables/progress-column/tooltip]{meta='title="admin/stock.go"'}

::include[../../php/examples/shop/docs/tables/progress-column.php#tables/progress-column/tooltip]{meta='title="app/Admin/ProductResource.php"'}

Both functions run on the server for each record. If a row doesn't need an explanation, return :rust[`None`]:go[an empty string].

## Measuring related records

You may measure how many related records there are using :rust[`ProgressColumn::count`]:go[`table.NewCountProgressColumn`]:php[`ProgressColumn::count`]. Here, the shop rewards customers on their tenth order:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/progress_column.rs#tables/icon-column/progress-column-8]{meta='preview="Ethan Carter with a bar for 7 of 10 orders and Poppy Turner with a bar for 1 of 10."'}

::include[../../go/examples/shop/docs/tables/icon-column/progress-column/admin/stock.go#tables/icon-column/progress-column-8]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/progress-column.php#tables/icon-column/progress-column-8]{meta='title="app/Admin/CustomerResource.php"'}

:::go
The customer model holds the count in a field named `OrdersCount` and tagged `model:"count"`.
:::

If the reward depends on how much a customer spends, use :rust[`ProgressColumn::sum`]:go[`table.NewSumProgressColumn`]:php[`ProgressColumn::sum`]. Pass the relationship and :rust[the field to add up]:go[a function that returns the field to add up]:php[the field to add up]:

::include[../../rust/examples/shop/docs/tables-columns/src/icon_column/progress_column.rs#tables/icon-column/progress-column-9]{meta='preview="Ethan Carter with a full bar for 1,149 of 1,000 and Poppy Turner with a short bar for 129 of 1,000."'}

::include[../../go/examples/shop/docs/tables/icon-column/progress-column/admin/stock.go#tables/icon-column/progress-column-9]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/progress-column.php#tables/icon-column/progress-column-9]{meta='title="app/Admin/CustomerResource.php"'}

:::go
Here, the model needs a field tagged `model:"sum=orders.total"`.
:::

:::warning
A count or a sum includes every related record that isn't in the trash, even those the user may not view.:rust[ In a panel with tenants, it also includes related records of other tenants.]:go[ In a panel with tenants, it also includes related records of other tenants.] If the number is private, [restrict the column](columns.md#restricting-access-to-a-column).
:::

As with [relationship columns](relationship-columns.md), you may sort by a count unless the table uses cursor pagination. You can't sort by a related sum.

:::rust
A progress column needs a number. For example, if you pass the product status, the compiler rejects the column:

::include[../../rust/examples/shop/tests/compile_fail/tables/icon_column/usage_2.rs#tables/icon-column/progress-column-2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

The compiler reports:

```text
error[E0277]: a number modifier or constraint can't apply to a column of type `ProductStatus`
```
:::

## Available methods

A progress column also has the [methods that columns share](columns.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Value | `ProgressColumn::new` | `NewProgressColumn` | `ProgressColumn::make` | Show a number as a bar. |
| Maximum | `max_value`, `max`, `max_with` | `MaxValue`, `Max`, `MaxFunc` | `maxValue`, `max`, `maxUsing` | Use a fixed target, a field or a function. |
| Colors | `color`, `thresholds` | `Color`, `Thresholds`, `ProgressThreshold` | `color`, `thresholds` | Choose the starting color and when it changes. |
| Warning | `lower_is_better` | `LowerIsBetter` | `lowerIsBetter` | Warn at 75% and show danger at 100%. |
| Missing value | `placeholder` | `Placeholder` | `placeholder` | Show text when the number is missing. |
| Context | `description_with`, `tooltip_with` | `DescriptionFunc`, `TooltipFunc` | `descriptionUsing`, `tooltipUsing` | Explain the bar below it or on hover and focus. |
| Related records | `ProgressColumn::count`, `ProgressColumn::sum` | `NewCountProgressColumn`, `NewSumProgressColumn` | `ProgressColumn::count`, `ProgressColumn::sum` | Measure a count or sum against a target. |
