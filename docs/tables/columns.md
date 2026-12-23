---
title: Columns
description: Choose column headings, control who sees each value and arrange rows on narrow screens.
type: reference
related:
  - tables/text-column
  - tables/relationship-columns
  - tables/editable-columns
  - tables/layout
---

## Introduction

A column shows one value from each record in your [table](index.md). For example, you may count each customer's orders and give the count a heading using the :rust[`label`]:go[`Label`]:php[`label`] method:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/2]{meta='preview="An Orders column holding the two customers’ order counts, 7 and 1."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/2]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/columns.php#tables/column-basics/2]{meta='title="app/Admin/CustomerResource.php"'}

By default, Halogen looks for a label in your catalog. If there isn't one, it turns the field name into a heading such as **Created at**.

The options on this page work across several kinds of columns. Each column also has its own options, such as formatting a [price](text-column.md) or cropping a [photo](image-column.md).

## Explaining a heading

If your team needs to know what a total includes, you may add a :rust[`header_tooltip`]:go[`HeaderTooltip`]:php[`headerTooltip`]. A help icon appears beside the heading, and the explanation opens when the user hovers over the icon, focuses it or presses it:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/3]{meta='preview="Order numbers beside a Total column with $378.00, $129.00 and $64.50 and a help icon beside its heading."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/columns.php#tables/column-basics/3]{meta='title="app/Admin/OrderResource.php"'}

:::rust
A long heading can take up more room than the values below it. To let it run onto a second line, use the `wrap_header` method:
:::

:::go
A long heading can take up more room than the values below it. To let it run onto a second line, use the `WrapHeader` method:
:::

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/4]{meta='preview="Customer names beside 7 and 1 under the heading Number of orders placed, split across lines."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/4]{meta='title="admin/customers.go"'}

## Sorting and searching

To let your team sort the table by clicking a heading, use the :rust[`sortable`]:go[`Sortable`]:php[`sortable`] method:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/5]{meta='preview="A Placed at column of order dates and times under a sortable header, with a Display button above the list."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/5]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/columns.php#tables/column-basics/5]{meta='title="app/Admin/OrderResource.php"'}

By default, records without a value come last in both directions.

:::rust
If you're packing orders, you may want those that haven't shipped to come first. Pass `Nulls::First` to `sort_nulls`:
:::

:::go
If you're packing orders, you may want those that haven't shipped to come first. Pass `table.NullsFirst` to `SortNulls`:
:::

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/16]{meta='preview="A Shipped at column sorted with an empty date above November 15, 2026."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/16]{meta='title="admin/orders.go"'}

If the table uses [cursor pagination](sorting-and-pagination.md), only make a column sortable if every record has a value for it.

To include a column in the table's search, use the :rust[`searchable`]:go[`Searchable`]:php[`searchable`] method:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/6]{meta='preview="An Email column with ethan.carter@example.com and poppy.turner@example.com under a Search Email box."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/6]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/columns.php#tables/column-basics/6]{meta='title="app/Admin/CustomerResource.php"'}

:::rust
You may also give a column [its own search box](searching.md).
:::

:::go
You may also give a column [its own search box](searching.md).
:::

## Letting users choose their columns

If some people need a column and others don't, you may make it :rust[`toggleable`]:go[`Toggleable`]:php[`toggleable`]. Your team can hide it under **Display**:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/7]{meta='preview="The open Columns menu with Created at selected."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/7]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/columns.php#tables/column-basics/7]{meta='title="app/Admin/CustomerResource.php"'}

To leave a column hidden until someone chooses it, use :rust[`toggleable_hidden_by_default`]:go[`ToggleableHiddenByDefault`]:php[`toggleableHiddenByDefault`]:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/8]{meta='preview="The open Columns menu with Name visible and Phone unchecked."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/8]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/columns.php#tables/column-basics/8]{meta='title="app/Admin/CustomerResource.php"'}

The browser remembers each user's choices for the resource.

:::warning
A column hidden by default still reaches the browser. If only some users may read it, check a policy ability instead.
:::

## Restricting access to a column

You may pass a policy ability to :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`]. The ability receives the user without a record, since it decides whether they can see the whole column:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/9]

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/9]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/columns.php#tables/column-basics/9]{meta='title="app/Admin/CustomerResource.php"'}

For example, only admins may see how much a customer has spent. Here is the policy and the customer table as a member of staff sees it:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/1]{meta='title="src/admin/resources/customers.rs" preview="Customers under a search box and a Display button, with sortable Name, Country, Orders and Customer since columns: Ethan Carter with 7 orders and Poppy Turner with 1."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/1]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Policies/CustomerPolicy.php#tables/column-basics/1]{meta='title="app/Policies/CustomerPolicy.php"'}

::include[../../php/examples/shop/docs/app/Pages/Spending/CustomerResource.php#tables/column-basics/1]{meta='title="app/Admin/CustomerResource.php"'}

Halogen checks the ability on every request. If it fails, Halogen removes the column from the table definition, the records, searches, sorts and filters.

To leave a column out for everyone, use the :rust[`hidden`]:go[`Hidden`]:php[`hidden`] method:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/10]

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/10]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/columns.php#tables/column-basics/10]{meta='title="app/Admin/CustomerResource.php"'}

## Fitting the available space

If a column is useful only when there's room, you may set a minimum size using :rust[`visible_from`]:go[`VisibleFrom`]:php[`visibleFrom`]. Halogen measures the table's container, so the same table can show fewer columns in a side panel:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/11]{meta='preview="A Name column with Country beside it."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/11]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/columns.php#tables/column-basics/11]{meta='title="app/Admin/CustomerResource.php"'}

When rows turn into [cards](#cards), a card may still show the column.

You may pass a CSS width to the :rust[`width`]:go[`Width`]:php[`width`] method. In this example, the order number takes up `8rem`:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/14]{meta='preview="A narrow Number column beside a delivery note that wraps."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/14]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/columns.php#tables/column-basics/14]{meta='title="app/Admin/OrderResource.php"'}

:::rust
To give a column the space the others leave, use `grow`. This also works inside a [split](layout.md):
:::

:::go
To give a column the space the others leave, use `Grow`. This also works inside a [split](layout.md):
:::

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/15]{meta='preview="A Number column beside a Notes column that fills the rest of the row."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/15]{meta='title="admin/orders.go"'}

### Aligning the values

You may line up counts along the end of the column using :rust[`alignment`]:go[`Alignment`]:php[`alignment`]. The heading follows the values:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/12]{meta='preview="Customer names beside an Orders count column, with 7 and 1 at the end of their cells."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/12]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/columns.php#tables/column-basics/12]{meta='title="app/Admin/CustomerResource.php"'}

:::rust
By default, values sit in the middle of a tall row. To line up a date with the first line of a note, use `vertical_alignment`:
:::

:::go
By default, values sit in the middle of a tall row. To line up a date with the first line of a note, use `VerticalAlignment`:
:::

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/13]{meta='preview="A placement date aligned with the top of a delivery note that takes several lines."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/13]{meta='title="admin/orders.go"'}

### Choosing what appears on a card [#cards]

When the table is too narrow for rows, Halogen shows a card for each record. By default, it uses the record title or the first plain text column as the heading. It also looks for a badge, an image and up to two more values.

:::rust
You may choose the heading and the line below it using `card_title` and `card_description`. Use `card_badge` for the badge that starts the last line and `card_meta` for each fact after it. A card leaves out a fact that's empty, unless its column has a placeholder:
:::

:::go
You may choose the heading and the line below it using `CardTitle` and `CardDescription`. Use `CardBadge` for the badge that starts the last line and `CardMeta` for each fact after it. A card leaves out a fact that's empty, unless its column has a placeholder:
:::

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/17]{meta='preview="Order 10263 with its destination, status badge and total. On a narrow screen, they form a card."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/17]{meta='title="admin/orders.go"'}

:::rust
If you narrow your browser window, the example turns into a card.
:::

:::go
If you narrow your browser window, the example turns into a card.
:::

:::rust
Once you assign a place to any column, the card shows only the columns with a place and the one that links to the record. You may also [put a photo beside the title](image-column.md#card_image).
:::

:::go
Once you assign a place to any column, the card shows only the columns with a place and the one that links to the record. You may also [put a photo beside the title](image-column.md#card_image).
:::

## Linking a cell [#url_with]

You may link a text or icon cell to a different destination for each record using :rust[`url_with`]:go[`URLFunc`]:php[`urlUsing`]. For example, clicking a customer's email address can open a message to them:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/18]{meta='preview="Two linked customer email addresses under the Email heading."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/18]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/columns.php#tables/column-basics/18]{meta='title="app/Admin/CustomerResource.php"'}

The function runs on the server for each row. Return :rust[`None`]:go[an empty string]:php[`null`] to keep the row's usual destination.

:::php
Links normally open in the same tab. You may keep the table open using `openUrlInNewTab`.
:::

### Linking to a related record [#url_to_related]

If the text comes from a [related record](relationship-columns.md), use :rust[`url_to_related`]:go[`URLToRelated`]:php[`urlToRelated`] to link to its page. Links normally open in the same tab. You may keep the table open using :rust[`open_url_in_new_tab`]:go[`OpenURLInNewTab`]:php[`openUrlInNewTab`]:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/19]{meta='preview="A Customer column with links to Ethan Carter and Poppy Turner."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/19]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/columns.php#tables/column-basics/19]{meta='title="app/Admin/OrderResource.php"'}

The relationship must point to one record and its model must have a resource in the panel. For a belongs-to relationship, the foreign key must hold the related record's primary key.

Halogen looks up the related records for the page together. The link opens the view page if the user may view the record, or the edit page if they may only edit it. If the scope or policy rules out both pages, the user sees the text alone.

## Available methods

These are the options you may use on a column. Sorting, searching and links depend on the kind of column and where its value comes from.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Heading | `label` | `Label` | `label` | Choose the text above the values. |
| Help | `header_tooltip` | `HeaderTooltip` | `headerTooltip` | Explain a heading with a help icon. |
| Long headings | `wrap_header` | `WrapHeader` | | Let a heading take several lines. |
| Sorting | `sortable`, `sort_nulls` | `Sortable`, `SortNulls` | `sortable` | Allow sorting and place missing values first or last. |
| Search | `searchable` | `Searchable` | `searchable` | Look for matches in this column. |
| User choice | `toggleable`, `toggleable_hidden_by_default` | `Toggleable`, `ToggleableHiddenByDefault` | `toggleable`, `toggleableHiddenByDefault` | Let each user show or hide the column. |
| Access | `visible_for`, `hidden` | `VisibleFor`, `Hidden` | `visibleFor`, `hidden` | Check an ability or omit the column for everyone. |
| Container | `visible_from` | `VisibleFrom` | `visibleFrom` | Show the column when the table has room. |
| Width | `width`, `grow` | `Width`, `Grow` | `width` | Set a width or fill the remaining space. |
| Alignment | `alignment`, `vertical_alignment` | `Alignment`, `VerticalAlignment` | `alignment` | Position the heading and the values. |
| Cards | `card_title`, `card_description`, `card_badge`, `card_meta` | `CardTitle`, `CardDescription`, `CardBadge`, `CardMeta` | | Choose which values appear on a card and where. |
| Links | `url_with`, `open_url_in_new_tab` | `URLFunc`, `OpenURLInNewTab` | `urlUsing`, `openUrlInNewTab` | Choose a cell's destination and tab. |
| Relationship | `url_to_related` | `URLToRelated` | `urlToRelated` | Link to the related record's page. |
