---
title: Column basics
description: Set headers, visibility, width, alignment, card roles and links for table columns.
type: reference
related:
  - tables/text-column
  - tables/icon-column
  - tables/editable-cells
  - tables/relationship-columns
  - tables/layout
---

Give each column a heading and choose who can read its values.

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/1]{meta='title="src/admin/resources/customers.rs" preview="Customers under a search box and a View button, with sortable Name, Country, Orders and Customer since columns: Ethan Carter with 7 orders and Poppy Turner with 1."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/1]{meta='title="admin/customers.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Heading | `label` | `Label` | Replace the label derived from the field name. |
| Header help | `header_tooltip`, `wrap_header` | `HeaderTooltip`, `WrapHeader` | Explain a heading on hover or wrap it across lines. |
| Order | `sortable`, `sort_nulls` | `Sortable`, `SortNulls` | Sort from the header. Nulls come last in both directions unless you put them first. |
| Search | `searchable` | `Searchable` | Include the values in [search](search.md). |
| User choice | `toggleable`, `toggleable_hidden_by_default` | `Toggleable`, `ToggleableHiddenByDefault` | Let users hide the column or opt into one that starts hidden. |
| Access | `visible_for`, `hidden` | `VisibleFor`, `Hidden` | Require a policy ability or omit the column entirely. |
| Container width | `visible_from` | `VisibleFrom` | Show the column from a chosen container size up. |
| Alignment | `alignment`, `vertical_alignment` | `Alignment`, `VerticalAlignment` | Align the header and values horizontally and position values vertically. |
| Space | `width`, `grow` | `Width`, `Grow` | Set a CSS width or take the space other columns leave. |
| Card roles | `card_title`, `card_description`, `card_badge`, `card_meta` | `CardTitle`, `CardDescription`, `CardBadge`, `CardMeta` | Choose the heading, second line, badge and facts at the foot. |
| Cell link | `url_with`, `open_url_in_new_tab` | `URLFunc`, `OpenURLInNewTab` | Link a text or icon cell per record and optionally open another tab. |
| Related record | `url_to_related` | `URLToRelated` | Link a relationship’s text to the related resource. |
| Related card | `peek`, `peek_with` | `Peek`, `PeekFunc` | Show more of a related record in a card beside its text. |

### Headings and queries

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/2]{meta='preview="An Orders column holding the two customers’ order counts, 7 and 1."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/2]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/3]{meta='preview="A Total column of order totals in dollars, $378.00, $129.00 and $64.50, with a help icon beside its header."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/3]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/4]{meta='preview="Customer names beside counts 7 and 1 under an Orders placed this year header wrapped across lines."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/4]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/5]{meta='preview="A Placed at column of order dates and times under a sortable header, with a View button above the list."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/5]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/6]{meta='preview="An Email column with ethan.carter@example.com and poppy.turner@example.com under a Search Email box."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/6]{meta='title="admin/customers.go"'}

## Keep a value private

The browser remembers column choices. A hidden-by-default column still reaches the browser.

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/7]

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/7]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/8]

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/8]{meta='title="admin/customers.go"'}

Use a policy ability without a record argument for sensitive values. On each request the server removes denied columns from the schema, rows, search, sorts and filters.

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/9]

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/9]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/10]

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/10]{meta='title="admin/customers.go"'}

## Fit the available space

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/11]

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/11]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/12]{meta='preview="An Orders count column with the counts 7 and 1 set at the end of their cells."'}

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/12]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/13]

::include[../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/13]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/14]

::include[../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/14]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/15]

::include[../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/15]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/16]

::include[../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/16]{meta='title="admin/orders.go"'}

### Cards

Once you assign a role, the narrow card shows only columns with roles. An [image column](icon-column.md#image-column) can supply its picture.

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/17]

::include[../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/17]{meta='title="admin/orders.go"'}

## Link a cell [#url_with]

A URL callback runs on the server. Return no URL to keep the row’s destination.

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/18]

::include[../../go/examples/shop/docs/tables/column-basics/admin/customers.go#tables/column-basics/18]{meta='title="admin/customers.go"'}

### Link a related record [#url_to_related]

Use a relationship to one record with a registered resource. For a belongs-to relationship, the foreign key must hold its primary key.

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/19]

::include[../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/19]{meta='title="admin/orders.go"'}

### Peek at a related record [#peek]

A card shows what the reader would otherwise open the related page for. Resting the pointer or the keyboard’s focus on the value opens it, and so does pressing the value or, beside a link, its button.

::include[../../rust/examples/shop/docs/tables-columns/src/column_basics.rs#tables/column-basics/peek]

::include[../../go/examples/shop/docs/tables/column-basics/admin/orders.go#tables/column-basics/peek]{meta='title="admin/orders.go"'}

The card draws entries of the [infolist](../infolists/index.md) on the related resource, with their labels and access. :rust[`peek`]:go[`Peek`] takes those outside [lazy sections](../infolists/index.md), and :rust[`peek_with`]:go[`PeekFunc`] names them in order: a field, a :rust[`relationship`]:go[`Relationship`] or a :rust[`named`]:go[`Named`] computed entry.

It loads as it first opens and stays until the page’s data changes. The related policy’s :rust[`view`]:go[`View`] and query scope decide each card, so a reader without access sees the text alone.
