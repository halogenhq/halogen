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

Grouping puts records with the same value together under a heading. You may offer your team one or more ways to group a [table](index.md) using the :rust[`groups`]:go[`Groups`] method. Pass the column to :rust[`Group::new`]:go[`table.NewGroup`]:

::include[../../rust/examples/shop/docs/tables/src/grouping/mod.rs#tables/grouping/1]{meta='title="src/admin/resources/orders.rs" preview="Orders under the headings France, United Kingdom and United States, one order in each."'}

::include[../../go/examples/shop/docs/tables/grouping/admin/orders.go#tables/grouping/1]{meta='title="admin/orders.go"'}

Your team chooses a group under **Display**, in the **Group by** select. The table isn't grouped until they do.

The groups come in order, and your [sorting](sorting-and-pagination.md) then applies inside each one. If a group doesn't fit on one page, it continues on the next.

## Grouping by default

To open the table with a group already chosen, use the :rust[`default_group`]:go[`DefaultGroup`] method. Here the **Display** panel shows the choice:

::include[../../rust/examples/shop/docs/tables/src/grouping/mod.rs#tables/grouping/default]{meta='title="src/admin/resources/orders.rs" preview="Orders grouped by country, with the Display panel open and Group by set to Shipping country, ascending."'}

::include[../../go/examples/shop/docs/tables/grouping/admin/orders.go#tables/grouping/default]{meta='title="admin/orders.go"'}

You don't need to list this group again. It comes first in the select, before the others. Your team may still choose **Not grouped**. A link does the same with an empty group, as in `/admin/orders?group=`.

## Naming a group

Halogen names a group after its column or its relationship. You may choose another name for the select using the :rust[`label`]:go[`Label`] method:

::include[../../rust/examples/shop/docs/tables/src/grouping/mod.rs#tables/grouping/label]{meta='title="src/admin/resources/orders.rs" preview="Orders grouped by country, with the Display panel open and Group by set to Destination."'}

::include[../../go/examples/shop/docs/tables/grouping/admin/orders.go#tables/grouping/label]{meta='title="admin/orders.go"'}

### Naming each group

By default, each heading shows the value from the database. You may write your own headings using the :rust[`labels`]:go[`Labels`] method:

::include[../../rust/examples/shop/docs/tables/src/grouping/mod.rs#tables/grouping/labels]{meta='title="src/admin/resources/orders.rs" preview="Orders under the headings Being packed, Waiting for payment and With the carrier."'}

::include[../../go/examples/shop/docs/tables/grouping/admin/orders.go#tables/grouping/labels]{meta='title="admin/orders.go"'}

:::go
If your enum has a `Label` method, `EnumLabels` reads the headings from it, as in `EnumLabels(models.OrderStatuses...)`.
:::

The groups follow the order of your list. Any value that isn't on the list comes last, under its own name.

## Grouping by day

If you group by a date and time, almost every record gets its own group. To put a whole day together, use :rust[`Group::date`]:go[`table.NewDateGroup`]:

::include[../../rust/examples/shop/docs/tables/src/grouping/mod.rs#tables/grouping/3]{meta='title="src/admin/resources/orders.rs" preview="Orders under the headings Saturday, November 21, Friday, November 20 and Saturday, November 14, 2026."'}

::include[../../go/examples/shop/docs/tables/grouping/admin/orders.go#tables/grouping/3]{meta='title="admin/orders.go"'}

Days start and end in the user's time zone. The :rust[`descending`]:go[`Descending`] method puts the latest day first, and your team may reverse the order under **Display**.

## Grouping by a related record

You may group products by their category. Pass the belongs-to relationship and the field to use as the heading to :rust[`Group::relationship`]:go[`table.NewRelationshipGroup`]:

::include[../../rust/examples/shop/docs/tables/src/grouping/mod.rs#tables/grouping/2]{meta='title="src/admin/resources/products.rs" preview="Products under the headings Headphones, Kitchen and Lighting."'}

::include[../../go/examples/shop/docs/tables/grouping/admin/products.go#tables/grouping/2]{meta='title="admin/products.go"'}

Two categories with the same name stay apart, because Halogen groups by the record and not by its name. Products without a category come last.

## Folding a group

To let your team close the groups they don't need, use the :rust[`collapsible`]:go[`Collapsible`] method. Clicking a heading then hides its records:

::include[../../rust/examples/shop/docs/tables/src/grouping/mod.rs#tables/grouping/collapsible]{meta='title="src/admin/resources/orders.rs" preview="Orders grouped by country, with the United Kingdom group closed."'}

::include[../../go/examples/shop/docs/tables/grouping/admin/orders.go#tables/grouping/collapsible]{meta='title="admin/orders.go"'}

A long list may be easier to read with every group closed. The :rust[`collapsed`]:go[`Collapsed`] method opens the list on its headings alone, and your team opens the groups they need:

::include[../../rust/examples/shop/docs/tables/src/grouping/mod.rs#tables/grouping/collapsed]{meta='title="src/admin/resources/orders.rs" preview="Orders grouped by country, with every group closed but the United Kingdom."'}

::include[../../go/examples/shop/docs/tables/grouping/admin/orders.go#tables/grouping/collapsed]{meta='title="admin/orders.go"'}

You don't need :rust[`collapsible`]:go[`Collapsible`] beside it.

## Adding totals to a group

If your columns have [summaries](summaries.md), each group shows its own. For example, you may see the units in stock for each category. If only one column has a summary, it's in the group's heading. With more, an open group ends with a row of its own, and a closed one shows them all in its heading.

## Available methods

| Option | Rust | Go | Does |
|---|---|---|---|
| Choices | `groups` | `Groups` | Offer one or more groups. |
| Default | `default_group` | `DefaultGroup` | Open the table with a group chosen. |
| Value | `Group::new` | `NewGroup` | Group by the value of a column. |
| Day | `Group::date` | `NewDateGroup` | Group a date and time by its day. |
| Related record | `Group::relationship` | `NewRelationshipGroup` | Group by a related record. |
| Name | `label` | `Label` | Change the group's name in the select. |
| Headings | `labels` | `Labels`, `EnumLabels` | Write the headings and set their order. |
| Order | `descending` | `Descending` | Start from the highest value. |
| Folding | `collapsible`, `collapsed` | `Collapsible`, `Collapsed` | Let your team close a group, or start with every group closed. |
