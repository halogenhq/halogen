---
title: Lay out a table on every screen
description: Configure mobile cards, card grids, responsive columns, grouped headers, user layouts and read-only tables.
type: how-to
related:
  - tables/column-basics
  - tables/empty-state
  - tables/saved-views
  - panels/branding
  - testing/browser-tests
prerequisites:
  - tables
filament: stackedOnMobile
---

Start with the columns of your [resource's table](index.md). Choose what a phone's card shows, then decide whether wider screens get cards too.

## Show records as cards on a phone

Below the window's `sm` breakpoint of `40rem`, the list turns its rows into cards. The card's title links to the record. Selection and the record actions stay reachable, and staff sort through **Sort by**.

### Choose what a card shows

Without a role on any column, the card takes the record title's column for its title, or else the first text column without a badge. It takes the first badge, the first visible image column for the image at its start, and up to two visible values after the title for its metadata, images left out.

A role on any column switches to explicit placement, where [`CardImage`](image-column.md#card_image) places an image column. In the orders' resource, `CardTitle` makes the order's number the title, `CardDescription` the customer's name the description and `CardBadge` the status the badge. `CardMeta` puts the total and the placement time in the metadata, and the shipping country stays in the row layout.

::include[../../../go/examples/shop/docs/tables/layout/admin/orders.go#tables/layout/1]{meta='title="admin/orders.go"'}

Hidden columns stay off the cards. `WithoutStackedOnMobile` keeps scrolling rows on a phone.

## Lay records out as cards

`ColumnsLayout` shows cards at every width. It takes columns, and the `table.NewSplit`, `table.NewStack` and `table.NewPanel` layouts of them. Each product's card shows up to three images and a stack with the product's name above its category. From `schema.ContainerSizeXS`, the split places the price beside the stack, and the collapsed panel holds the SKU.

::include[../../../go/examples/shop/docs/tables/layout/cards/products.go#tables/layout/2]{meta='title="admin/products.go"'}

Growing children share the split's spare width. A panel takes `Collapsible`, or `Collapsed` to start closed. The layout's columns join the table's, so the column manager and the sort menu keep working.

`ResponsiveContentGrid` starts at one card a line here, then fits two from `ContainerSize3XL` and three from `ContainerSize5XL`. `ContentGrid` takes a number alone, and fits up to that many cards a line at `14rem` each.

## Hide columns on narrow tables

A column's `VisibleFrom` reads the table container's width. Wide rows scroll inside the table, while the headers stay below the panel bar. Selection, expansion and pinned columns stay at the start. `RecordActionsPosition` with `schema.RecordActionsPositionBeforeColumns` or `schema.RecordActionsPositionBeforeCells` moves the record actions ahead of the data.

## Head columns together

`Table.ColumnGroup` takes a `table.NewColumnGroup`, whose columns join the table after its other columns. In the orders' table, **Fulfilment** spans the destination and the shipment time, and an order that hasn't shipped shows **Not yet**.

::include[../../../go/examples/shop/docs/tables/layout/admin/orders.go#tables/layout/3]{meta='title="admin/orders.go"'}

The group's `Alignment` aligns the heading, and `WrapHeader` lets it wrap. Hiding a member narrows the span, moving a column can split it, and hiding every member removes the heading.

## Let users arrange their columns

A `Toggleable` column offers **Columns** under **View**. This table lets staff toggle the status and the total, in a modal of two columns, over comfortable rows in place of the compact default.

::include[../../../go/examples/shop/docs/tables/layout/admin/orders.go#tables/layout/4]{meta='title="admin/orders.go"'}

`ColumnManagerLayout` picks a dropdown or a modal, and `ColumnManagerColumns` one to four columns in it. Staff hide, reorder, pin at the start and resize columns between 48 and 960 pixels. **Apply** commits the choices, and **Reset layout** restores the declaration.

The browser remembers a layout per user, panel and resource. It drops the column names that the table lacks, and clears the layouts on logout. [Saved views](saved-views.md) keep layouts on the server, beside the [search](search.md) and the filters.

## Shade, border and tint rows

`Heading` and `Description` go above the table, and `ColumnBorders()` draws vertical rules. This product table shades alternate rows with `Striped()`. The server calls `RecordColorFunc` for each product, which returns `schema.ColorDanger` when the stock falls below 30, and `""` to leave the row as it is. A design system's color keeps its contrast in both themes.

::include[../../../go/examples/shop/docs/tables/layout/cards/products.go#tables/layout/5]{meta='title="admin/products.go"'}

## Make a table read-only for some users

`ReadOnlyFor` takes an ability that takes no record. Here `ReadsCatalogOnly` holds for the staff, and the resource's policy stays as it is. Staff browse and search the products' names.

::include[../../../go/examples/shop/docs/tables/layout/readonly/products.go#tables/layout/6]{meta='title="admin/products.go"'}

A read-only user gets no selection, no reorder controls and no table actions. The table's schema carries `readOnly`, the editable cells are disabled, and the empty state's and the columns' actions are left out. A cell's write answers `403`. A record's view and edit pages, and the page's header, offer their actions under their own authorization. The ability is checked on each request.

## See also

- How-to: [Search a table](search.md)
- How-to: [Design the empty state](empty-state.md)
- Reference: [TextColumn](text-column.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test tables](../testing/tables.md)
