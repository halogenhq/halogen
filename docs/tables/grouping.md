---
title: Grouping
description: Put records with the same value, day or related record together under a heading.
type: how-to
related:
  - tables/summaries
  - tables/sorting-and-pagination
  - tables/relationship-columns
---

## Introduction [#grouping]

Grouping puts records with the same value together under a heading. You may offer your team one or more ways to group a [table](index.md) using :rust[`groups`]:go[`Groups`]:php[`groups`]. Pass the column to :rust[`Group::new`]:go[`table.NewGroup`]:php[`Group::make`]:

::include[../../rust/examples/shop/docs/tables/src/grouping/mod.rs#tables/grouping/1]{meta='title="src/admin/resources/orders.rs" preview="Orders under the headings France, United Kingdom and United States, one order in each."'}

::include[../../go/examples/shop/docs/tables/grouping/admin/resource.go#tables/grouping/1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Tables/Grouping/OrderResource.php#tables/grouping/1]{meta='title="app/Admin/OrderResource.php"'}

Your team chooses a group under **Display**, in the **Group by** select. The table isn't grouped until they do.

The groups come in order, and your [sorting](sorting-and-pagination.md) then applies inside each one. If a group doesn't fit on one page, it continues on the next.

## Grouping by default

To open the table with a group already chosen, use :rust[`default_group`]:go[`DefaultGroup`]:php[`defaultGroup`]:

::include[../../rust/examples/shop/docs/tables/src/grouping/mod.rs#tables/grouping/default]{meta='title="src/admin/resources/orders.rs" preview="Orders grouped by country, with the Display panel open and Group by set to Shipping country, ascending."'}

::include[../../go/examples/shop/docs/tables/grouping/admin/orders.go#tables/grouping/default]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/grouping.php#tables/grouping/default]{meta='title="app/Admin/OrderResource.php"'}

:::rust
You don't need to list this group again. It comes first in the select, before the others.
:::

:::go
You don't need to list this group again. It comes first in the select, before the others.
:::

:::php
Pass the column of one of your groups. If it's none of them, the panel doesn't start.
:::

Your team may still choose **Not grouped**. A link does the same with an empty group, as in `/admin/orders?group=`.

## Naming a group

By default, Halogen names a group after its column or its relationship. You may choose another name for the select using :rust[`label`]:go[`Label`]:php[`label`]:

::include[../../rust/examples/shop/docs/tables/src/grouping/mod.rs#tables/grouping/label]{meta='title="src/admin/resources/orders.rs" preview="Orders grouped by country, with the Display panel open and Group by set to Destination."'}

::include[../../go/examples/shop/docs/tables/grouping/admin/orders.go#tables/grouping/label]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/grouping.php#tables/grouping/label]{meta='title="app/Admin/OrderResource.php"'}

### Naming each group

By default, each heading shows the value from the database. You may write your own headings using :rust[`labels`]:go[`Labels`]:php[`labels`]:

::include[../../rust/examples/shop/docs/tables/src/grouping/mod.rs#tables/grouping/labels]{meta='title="src/admin/resources/orders.rs" preview="Orders under the headings Being packed, Waiting for payment and With the carrier."'}

::include[../../go/examples/shop/docs/tables/grouping/admin/orders.go#tables/grouping/labels]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/grouping.php#tables/grouping/labels]{meta='title="app/Admin/OrderResource.php"'}

:::rust
If the column holds an [enum](../resources/enums.md), pass its labels, as in `.labels(OrderStatus::options())`.
:::

:::go
If the column holds an [enum](../resources/enums.md), `EnumLabels` reads the headings from it, as in `EnumLabels(models.OrderStatuses...)`.
:::

:::php
If the column holds an [enum](../resources/enums.md), `Group::enum` names a heading after each case, as in `Group::enum($order->status)`. The groups follow the order of the cases.
:::

The groups follow the order of your list. Any value that isn't on the list comes last, under its own name.

## Grouping by day

If you group by a date and time, almost every record gets its own group. To put a whole day together, use :rust[`Group::date`]:go[`table.NewDateGroup`]:php[`Group::date`]:

::include[../../rust/examples/shop/docs/tables/src/grouping/mod.rs#tables/grouping/3]{meta='title="src/admin/resources/orders.rs" preview="Orders under the headings Saturday, November 21, Friday, November 20 and Saturday, November 14, 2026."'}

::include[../../go/examples/shop/docs/tables/grouping/admin/orders.go#tables/grouping/3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/grouping.php#tables/grouping/3]{meta='title="app/Admin/OrderResource.php"'}

Days start and end in the user's time zone. In this example, :rust[`descending`]:go[`Descending`]:php[`descending`] puts the latest day first. Your team may reverse the order under **Display**.

## Grouping by a related record

You may group products by their category. Pass :rust[the belongs-to relationship and the field to use as the heading]:go[the field to use as the heading, through the belongs-to relationship,]:php[the category's name, as in `$product->category->name`,] to :rust[`Group::relationship`]:go[`table.NewGroup`]:php[`Group::relationship`]:

::include[../../rust/examples/shop/docs/tables/src/grouping/mod.rs#tables/grouping/2]{meta='title="src/admin/resources/products.rs" preview="Products under the headings Headphones, Kitchen and Lighting."'}

::include[../../go/examples/shop/docs/tables/grouping/admin/products.go#tables/grouping/2]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/grouping.php#tables/grouping/2]{meta='title="app/Admin/ProductResource.php"'}

Two categories with the same name stay apart, because Halogen groups by the record and not by its name. Products without a category come last.

## Folding a group

To let your team close the groups they don't need, use :rust[`collapsible`]:go[`Collapsible`]:php[`collapsible`]. Clicking a heading then hides its records:

::include[../../rust/examples/shop/docs/tables/src/grouping/mod.rs#tables/grouping/collapsible]{meta='title="src/admin/resources/orders.rs" preview="Orders grouped by country, with the United Kingdom group closed."'}

::include[../../go/examples/shop/docs/tables/grouping/admin/orders.go#tables/grouping/collapsible]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/grouping.php#tables/grouping/collapsible]{meta='title="app/Admin/OrderResource.php"'}

A long list may be easier to read with every group closed. To open the list on its headings alone, use :rust[`collapsed`]:go[`Collapsed`]:php[`collapsed`]. Your team then opens the groups they need:

::include[../../rust/examples/shop/docs/tables/src/grouping/mod.rs#tables/grouping/collapsed]{meta='title="src/admin/resources/orders.rs" preview="Orders grouped by country, with every group closed but the United Kingdom."'}

::include[../../go/examples/shop/docs/tables/grouping/admin/orders.go#tables/grouping/collapsed]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/grouping.php#tables/grouping/collapsed]{meta='title="app/Admin/OrderResource.php"'}

You don't need :rust[`collapsible`]:go[`Collapsible`]:php[`collapsible`] beside it.

## Adding totals to a group

If your columns have [summaries](summaries.md), each group shows its own. For example, you may see the units in stock for each category.

If only one column has a summary, it's in the group's heading. With more, an open group ends with a row of its own, and a closed one shows them all in its heading.

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Choices | `groups` | `Groups` | `groups` | Offer one or more groups. |
| Default | `default_group` | `DefaultGroup` | `defaultGroup` | Open the table with a group chosen. |
| Value | `Group::new` | `NewGroup` | `Group::make` | Group by the value of a column. |
| Day | `Group::date` | `NewDateGroup` | `Group::date` | Group a date and time by its day. |
| Related record | `Group::relationship` | `NewGroup` | `Group::relationship` | Group by a related record. |
| Name | `label` | `Label` | `label` | Change the group's name in the select. |
| Headings | `labels` | `Labels`, `EnumLabels` | `labels`, `Group::enum` | Write the headings and set their order. |
| Order | `descending` | `Descending` | `descending` | Start from the highest value. |
| Folding | `collapsible`, `collapsed` | `Collapsible`, `Collapsed` | `collapsible`, `collapsed` | Let your team close a group, or start with every group closed. |
