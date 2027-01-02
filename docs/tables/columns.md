---
title: Columns
description: Choose column headings, control who sees each value and arrange rows on narrow screens.
---

## Introduction

A column shows one value from each record in your [table](index.md). By default, Halogen looks for its heading in your catalog. If there isn't one, it turns the field name into a heading such as **Created at**.

You may write your own heading using the :rust[`label`]:go[`Label`]:php[`label`] method. Here, one column counts each customer's orders:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/2]{meta='preview="An Orders column holding the two customers’ order counts, 7 and 1."'}

::include[../../go/examples/shop/docs/tables/column-basics/counts/admin/resource.go#tables/column-basics/2]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Tables/Columns/CustomerResource.php#tables/column-basics/2]{meta='title="app/Admin/CustomerResource.php"'}

The options on this page work on several kinds of columns. Each kind also has its own, such as formatting a [price](text-column.md) or cropping a [photo](image-column.md).

## Explaining a heading

If your team needs to know what a total includes, you may explain it using :rust[`header_tooltip`]:go[`HeaderTooltip`]:php[`headerTooltip`]. A help icon appears beside the heading, and the explanation opens when the user hovers over the icon, focuses it or presses it:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/3]{meta='preview="Order numbers beside a Total column with $378.00, $129.00 and $64.50 and a help icon beside its heading."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/columns.php#tables/column-basics/3]{meta='title="app/Admin/OrderResource.php"'}

A long heading can take up more room than the values below it. To let it continue on a second line, use :rust[`wrap_header`]:go[`WrapHeader`]:php[`wrapHeader`]:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/4]{meta='preview="Customer names beside 7 and 1 under the heading Number of orders placed, split across lines."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/4]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/columns.php#tables/column-basics/4]{meta='title="app/Admin/CustomerResource.php"'}

## Sorting and searching

To let your team sort the table by clicking a heading, use :rust[`sortable`]:go[`Sortable`]:php[`sortable`]:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/5]{meta='preview="A Placed at column of order dates and times under a sortable header."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/5]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/columns.php#tables/column-basics/5]{meta='title="app/Admin/OrderResource.php"'}

By default, records without a value come last in both directions. If you're packing orders, you may want those that haven't shipped to come first. Pass :rust[`Nulls::First` to `sort_nulls`]:go[`table.NullsFirst` to `SortNulls`]:php[`Nulls::First` to `sortNulls`]:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/16]{meta='preview="A Shipped at column sorted with an empty date above November 15, 2026."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/16]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/columns.php#tables/column-basics/16]{meta='title="app/Admin/OrderResource.php"'}

If the table uses [cursor pagination](sorting-and-pagination.md#keep-a-cursor-stable), only make a column sortable if every record has a value for it.

To include a column in the table's search, use :rust[`searchable`]:go[`Searchable`]:php[`searchable`]:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/6]{meta='preview="An Email column with ethan.carter@example.com and poppy.turner@example.com under a Search by Email box."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/6]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/columns.php#tables/column-basics/6]{meta='title="app/Admin/CustomerResource.php"'}

You may also give a column [its own search box](searching.md#giving-a-column-its-own-search-box).

## Letting users choose their columns

If some people need a column and others don't, you may make it :rust[`toggleable`]:go[`Toggleable`]:php[`toggleable`]. Your team can then hide it under **Display**:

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

If only some users may see a column, pass a policy ability to :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`]. The ability receives the user without a record, since it decides about the whole column:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/9]

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/9]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/columns.php#tables/column-basics/9]{meta='title="app/Admin/CustomerResource.php"'}

For example, only admins may see how much a customer has spent. Here is the policy and the customer table as a member of staff sees it:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/1]{meta='title="src/admin/resources/customers.rs" preview="Customers under a search box and a Display button, with sortable Name, Country, Orders and Customer since columns: Ethan Carter with 7 orders and Poppy Turner with 1."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/1]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Policies/CustomerPolicy.php#tables/column-basics/1]{meta='title="app/Policies/CustomerPolicy.php"'}

::include[../../php/examples/shop/docs/app/Pages/Spending/CustomerResource.php#tables/column-basics/1]{meta='title="app/Admin/CustomerResource.php"'}

Halogen checks the ability on every request. For a user who doesn't pass, the server leaves out the column and its values. They can't search, sort or filter by it either.

To leave a column out for everyone, use the :rust[`hidden`]:go[`Hidden`]:php[`hidden`] method:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/10]

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/10]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/columns.php#tables/column-basics/10]{meta='title="app/Admin/CustomerResource.php"'}

## Fitting the available space

If a column is useful only when there's room, you may set a minimum size using :rust[`visible_from`]:go[`VisibleFrom`]:php[`visibleFrom`]. Halogen measures the table and not the window, so the same table can show fewer columns in a side panel:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/11]{meta='preview="A Name column with Country beside it."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/11]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/columns.php#tables/column-basics/11]{meta='title="app/Admin/CustomerResource.php"'}

When rows turn into [cards](#cards), a card may still show the column.

To set a column's width, pass a CSS value to :rust[`width`]:go[`Width`]:php[`width`]. In this example, the order number takes up `8rem`:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/14]{meta='preview="A narrow Number column beside a delivery note that wraps."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/14]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/columns.php#tables/column-basics/14]{meta='title="app/Admin/OrderResource.php"'}

To give a column the space the others leave, use :rust[`grow`]:go[`Grow`]:php[`grow`]. This also works inside a [split](layout.md#laying-out-a-card):

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/15]{meta='preview="A Number column beside a Notes column that fills the rest of the row."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/15]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/columns.php#tables/column-basics/15]{meta='title="app/Admin/OrderResource.php"'}

### Aligning the values

Text starts at the start of its column. Counts, sums and averages of related records line up at the end, as do numbers that you [format](text-column.md#text-formatting). To move the values of a column, use :rust[`alignment`]:go[`Alignment`]:php[`alignment`]. The heading follows them:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/12]{meta='preview="Customer names beside a Country column, whose values line up at the end of their cells."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/12]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/columns.php#tables/column-basics/12]{meta='title="app/Admin/CustomerResource.php"'}

By default, values sit in the middle of a tall row. To line up a date with the first line of a note, use :rust[`vertical_alignment`]:go[`VerticalAlignment`]:php[`verticalAlignment`]:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/13]{meta='preview="A placement date aligned with the top of a delivery note that takes several lines."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/13]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/columns.php#tables/column-basics/13]{meta='title="app/Admin/OrderResource.php"'}

### Choosing what appears on a card [#cards]

When the table is too narrow for rows, such as on a phone, Halogen shows a card for each record. By default, the card's heading is the record title or the first plain text column. The card also shows a badge, an image and up to two more values if the table has them.

You may choose the heading and the line below it using :rust[`card_title`]:go[`CardTitle`]:php[`cardTitle`] and :rust[`card_description`]:go[`CardDescription`]:php[`cardDescription`]. Use :rust[`card_badge`]:go[`CardBadge`]:php[`cardBadge`] for the badge that starts the last line, and :rust[`card_meta`]:go[`CardMeta`]:php[`cardMeta`] for each fact after it. If several columns have a badge, the first one with a value starts the line and the others follow it:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/17]{meta='preview="Order 10263 with its destination, status badge and total. On a narrow screen, they form a card."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/17]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/columns.php#tables/column-basics/17]{meta='title="app/Admin/OrderResource.php"'}

If you narrow your browser window, the example turns into a card.

A card leaves out a fact that's empty, unless its column has a placeholder. Once you assign a place to any column, the card shows only the columns with a place and the one that links to the record. You may also [put a photo beside the title](image-column.md#card_image).

## Linking a cell [#url_with]

You may link a text, icon or [image](image-column.md#linking-the-photos) cell to a different address for each record using :rust[`url_with`]:go[`URLFunc`]:php[`urlUsing`]. Here, clicking a customer's email address opens a message to them:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/18]{meta='preview="Two linked customer email addresses under the Email heading."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/18]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/columns.php#tables/column-basics/18]{meta='title="app/Admin/CustomerResource.php"'}

The function runs on the server for each row. If a row should keep its usual link, return :rust[`None`]:go[an empty string]:php[`null`].

To open the records that belong to the row, such as the products of a category, [link to a filtered list](../resources/labels-and-urls.md#filtered-list).

By default, the link opens in the same tab. To keep the table open, add :rust[`open_url_in_new_tab`]:go[`OpenURLInNewTab`]:php[`openUrlInNewTab`].

### Linking to a related record [#url_to_related]

If the text comes from a [related record](relationship-columns.md), you may link to that record's page using :rust[`url_to_related`]:go[`URLToRelated`]:php[`urlToRelated`]. This example opens the page in a new tab:

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/19]{meta='preview="A Customer column with links to Ethan Carter and Poppy Turner."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/19]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/columns.php#tables/column-basics/19]{meta='title="app/Admin/OrderResource.php"'}

The relationship must point to one record, and its model must have a resource in the panel. For a belongs-to relationship, the foreign key must hold the related record's primary key.

The link opens the page that [the row of the record's own list](layout.md#choosing-what-a-click-does) opens: the edit page, or the view page if the user may only view the record. If the scope or policy rules out both, the user sees the text alone. Halogen looks up the related records of a page together, so a long page doesn't mean a query for each row.

## Available methods

These are the options you may use on a column. Sorting, searching and links depend on the kind of column and where its value comes from.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Heading | `label` | `Label` | `label` | Choose the text above the values. |
| Help | `header_tooltip` | `HeaderTooltip` | `headerTooltip` | Explain a heading with a help icon. |
| Long headings | `wrap_header` | `WrapHeader` | `wrapHeader` | Let a heading take several lines. |
| Sorting | `sortable`, `sort_nulls` | `Sortable`, `SortNulls` | `sortable`, `sortNulls` | Allow sorting and place missing values first or last. |
| Search | `searchable` | `Searchable` | `searchable` | Look for matches in this column. |
| User choice | `toggleable`, `toggleable_hidden_by_default` | `Toggleable`, `ToggleableHiddenByDefault` | `toggleable`, `toggleableHiddenByDefault` | Let each user show or hide the column. |
| Access | `visible_for`, `hidden` | `VisibleFor`, `Hidden` | `visibleFor`, `hidden` | Check an ability or omit the column for everyone. |
| Container | `visible_from` | `VisibleFrom` | `visibleFrom` | Show the column when the table has room. |
| Width | `width`, `grow` | `Width`, `Grow` | `width`, `grow` | Set a width or fill the remaining space. |
| Alignment | `alignment`, `vertical_alignment` | `Alignment`, `VerticalAlignment` | `alignment`, `verticalAlignment` | Position the heading and the values. |
| Cards | `card_title`, `card_description`, `card_badge`, `card_meta` | `CardTitle`, `CardDescription`, `CardBadge`, `CardMeta` | `cardTitle`, `cardDescription`, `cardBadge`, `cardMeta` | Choose which values appear on a card and where. |
| Links | `url_with`, `open_url_in_new_tab` | `URLFunc`, `OpenURLInNewTab` | `urlUsing`, `openUrlInNewTab` | Choose a cell's destination and tab. |
| Relationship | `url_to_related` | `URLToRelated` | `urlToRelated` | Link to the related record's page. |
