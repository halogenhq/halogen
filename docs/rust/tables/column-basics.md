---
title: Column basics
description: Configure shared column labels, visibility, alignment, widths, responsive roles and cell links.
type: reference
related:
  - tables/text-column
  - tables/layout
  - tables/search
  - tables/sort
  - users-and-access/authorization
prerequisites:
  - tables
filament: Column
---

A column tells the [resource list](index.md) which value to show and how users can work with it. Choose which values everyone can read before deciding which columns to hide on smaller screens.

## Usage

In `CustomerResource`, staff can search names, order customers by purchase count and show phone numbers on demand. The resource uses `CustomerPolicy` for access to customers. A separate ability, `ReportPolicy::view_revenue`, reserves the **Spent** total for admins.

::include[../../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/1]{meta='title="src/admin/resources/customers.rs" preview="Customers under a search box and a View button, with sortable Name, Country, Orders and Customer since columns: Ethan Carter with 7 orders and Poppy Turner with 1."'}

**Binds to:** the model value, relation or computed result named by the column constructor.

**Compiles only on:** the model and value types the builder accepts. A count supports sorting, for example, while a searchable text column needs a string.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Label](#label) | `label` | `impl Into<Label>` | Names the header. |
| [Header help](#header_tooltip) | `header_tooltip` | `impl Into<Label>` | Adds an explanation beside the header. |
| [Wrapped headers](#wrap_header) | `wrap_header` | None | Lets a long title span lines. |
| [Sorting](#sortable) | `sortable` | None | Offers a sort key. |
| [Search](#searchable) | `searchable` | None | Includes text in list search. |
| [User visibility](#toggleable) | `toggleable` | None | Lets users hide a visible column. |
| [Initially hidden columns](#toggleable_hidden_by_default) | `toggleable_hidden_by_default` | None | Lets users reveal a hidden column. |
| [Policy access](#visible_for) | `visible_for` | a policy method without a record | Checks an ability before sending a column. |
| [Withheld columns](#hidden) | `hidden` | None | Withholds the declaration from everyone. |
| [Minimum container width](#visible_from) | `visible_from` | `ContainerSize` | Reveals a column when its container fits. |
| [Horizontal alignment](#alignment) | `alignment` | `Alignment` | Positions contents across the cell. |
| [Vertical alignment](#vertical_alignment) | `vertical_alignment` | `VerticalAlignment` | Positions contents within a tall row. |
| [Column width](#width) | `width` | a CSS width | Sets the column's width. |
| [Remaining width](#grow) | `grow` | None | Uses spare width. |
| [Empty sort values](#sort_nulls) | `sort_nulls` | `Nulls` | Chooses where nulls sort. |
| [Card title](#card_title-card_description-card_badge-card_meta) | `card_title` | None | Provides the card heading. |
| [Card description](#card_title-card_description-card_badge-card_meta) | `card_description` | None | Adds supporting text. |
| [Card badge](#card_title-card_description-card_badge-card_meta) | `card_badge` | None | Places a badge beside the title. |
| [Card meta](#card_title-card_description-card_badge-card_meta) | `card_meta` | None | Adds a detail to the card. |
| [Value links](#url_with) | `url_with` | `Fn(&M) -> Option<String>` | Gives a cell its own destination. |
| [Related record links](#url_to_related) | `url_to_related` | None | Opens the related record's page. |

Check the individual column reference for the search, sorting and linking options it supports.

## The header

The header's texts take words or a [catalog key](../../panels/languages.md#label-your-own-fields-from-a-catalog).

### Label

The default label is the column's name in sentence case. On a customer row, `label` shortens the heading for the [order count](relationship-columns.md#textcolumncount) to **Orders**.

::include[../../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/2]{meta='preview="An Orders column holding the two customers’ order counts, 7 and 1."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.label)

### Header help [#header_tooltip]

Set `header_tooltip` to add a help control next to the heading. Hovering over, focusing or activating the control beside **Total** explains that shipping is included.

::include[../../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/3]{meta='preview="A Total column of order totals in dollars, $378.00, $129.00 and $64.50, with a help icon beside its header."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.header_tooltip)

### Wrapped headers [#wrap_header]

This `table` function gives the count a narrow `1%` width. `wrap_header()` splits **Orders placed this year** across lines, leaving room for the customer's name.

::include[../../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/4]{meta='preview="Customer names beside counts 7 and 1 under an Orders placed this year header wrapped across lines."'}

The example illustrates the header layout. `Customer::orders` counts all the customer's orders. For an annual count, scope the relation to that year.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.wrap_header)

## Finding records

### Sorting [#sortable]

Enable sorting on the placement timestamp with `sortable()`. Users can choose it in the header or under **Sort by**. The server accepts only declared user sorts. See [Sort a table](sort.md) for default and multi-column ordering.

::include[../../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/5]{meta='preview="A Placed at column of order dates and times under a sortable header, with a View button above the list."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.sortable)

### Search [#searchable]

To find customers by email, call `searchable()` on the email column. Column search takes `String` or `Option<String>`. See [Search a table](search.md) for other targets.

::include[../../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/6]{meta='preview="An Email column with ethan.carter@example.com and poppy.turner@example.com under a Search Email box."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.searchable)

## Visibility

### User visibility [#toggleable]

Add the signup date to **View** under **Columns** with `toggleable()`. The date starts visible. The browser remembers which of the available columns a user chooses to show.

::include[../../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/7]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.toggleable)

### Initially hidden columns [#toggleable_hidden_by_default]

Use `toggleable_hidden_by_default()` on the phone column to leave numbers out of the initial layout. Users can reveal them in the column manager.

::include[../../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/8]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.toggleable_hidden_by_default)

### Policy access [#visible_for]

Pass a record-free policy ability to `visible_for`. Halogen checks `ReportPolicy::view_revenue` on each request before including the sum of order totals.

::include[../../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/9]

Denial removes the column's schema, values and query operations. Its record callbacks don't run. Check whether any other visible declaration exposes the same attribute.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.visible_for)

### Withheld columns [#hidden]

Use `hidden()` to withhold a declaration for everyone. This phone column supplies no schema, record values, search or sort.

::include[../../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/10]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.hidden)

### Minimum container width [#visible_from]

`visible_from` measures the table container. The country appears from `ContainerSize::Md` (`28rem`). The browser still receives the value below that width.

::include[../../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/11]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.visible_from)

## Look

### Horizontal alignment [#alignment]

Choose `Alignment::Start`, `Center` or `End` for the header and cells. Numeric formatting defaults to end alignment. This customer column requests it explicitly for the count.

::include[../../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/12]{meta='preview="An Orders count column with the counts 7 and 1 set at the end of their cells."'}

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.alignment)

### Vertical alignment [#vertical_alignment]

Import `VerticalAlignment` from `halogen::table`. `Start` puts the placement time at the top of a tall order row. Use `End` for the bottom or keep the default `Center`.

::include[../../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/13]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.vertical_alignment)

### Column width [#width]

Give order numbers a CSS width of `8rem`. A width the user sets in the column manager takes precedence.

::include[../../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/14]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.width)

### Remaining width [#grow]

Let the notes take the leftover width with `grow()` and limit the text to two lines. Growing children in a split share the available space.

::include[../../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/15]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.grow)

### Empty sort values [#sort_nulls]

Missing shipment times sort last in either direction by default. Apply `Nulls::First` to show unshipped orders first.

::include[../../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/16]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.sort_nulls)

### Mobile card roles [#card_title-card_description-card_badge-card_meta]

Use `card_title` for the order number. Assign `card_description`, `card_badge` and `card_meta` to other values that belong on the phone card.

::include[../../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/17]

Any explicit role switches the card to explicit placement. A column hidden in the manager stays hidden on cards. See [Lay out a table on every screen](layout.md).

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.card_title)

## Links

A click on a cell opens its row's page. A column with a link of its own sends the click elsewhere. With both setters on one column, the last one applies.

### Value links [#url_with]

Use `url_with` on the email column to open a message addressed to the customer. The closure takes a `&Customer` and returns an optional URL for that cell.

::include[../../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/18]

The closure runs on the server for each row of the page. Halogen checks the URL's scheme, and a `None` or an unsafe URL leaves the row's link in effect. Use `open_url_in_new_tab()` to open the destination in a separate tab.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.url_with)

### Related record links [#url_to_related]

On the orders table, call `url_to_related()` on the [relationship column](relationship-columns.md#textcolumnrelationship) that shows the customer's name. Each name opens the customer it belongs to.

::include[../../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/19]

The related model's resource decides the destination for each record:

| The user's access to the related record | The cell opens |
|---|---|
| The policy's `view` allows it | Its View page |
| `view` denies it or the policy has none, and `update` allows it | Its Edit page |
| Neither allows it, or the resource's query leaves it out | The row's page, as a cell without a link |

Shop's `CustomerPolicy` has no `view`, so a customer's name opens the Edit page. The URL carries the related resource's [route key](../../resources/labels-and-urls.md): a link to an order ends in its number. A guest gets no link.

Each linked column adds one query to the page of records, which reads the related records for their policy. A `#[belongs_to]` relation's foreign key must hold the related record's primary key.

The panel refuses to boot when the relation holds several records, as an order's items do:

```text
OrderResource can't link `items__quantity` to its related record: `items` relates several records. Link a column of a relation to one record, or drop `url_to_related()`
```

It also refuses a related model without a resource of its own in the panel. A [nested resource](../../resources/relation-managers.md#nested-resources) doesn't count, since its URL needs a parent that the cell doesn't name. Link such a cell with [`url_with`](#url_with).

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.url_to_related)

## Testing

The test imports `app::admin::resources::CustomerResource`. It requests the list, selects the typed resource and checks for the country column with `assert_table_column_exists`.

::include[../../../rust/examples/shop/docs/tables-columns/tests/samples/column_basics.rs#tables/column-basics/20]{meta='title="tests/tables.rs"'}

For **Spent**, also request the list as staff. Check that both the schema and the records omit the restricted total. For a linked cell, compare `records.data.0.$cells.customer__name.url` with `equals`, and check with `missing` that a user without access gets none. [Test tables](../testing/tables.md) covers the assertions.

## See also

- How-to: [Lay out a table on every screen](layout.md)
- Explanation: [Tables, queries and filters](index.md)
- Reference: [Relationship and aggregate columns](relationship-columns.md)
- Testing: [Test tables](../testing/tables.md)
