---
title: Lay out a table on every screen
description: Arrange table rows as cards, groups or responsive columns.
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

Start with the columns in your [resource table](index.md). Choose the details a phone card should show, then decide whether to use a card layout on wider screens too.

## Show records as cards on a phone

Below the window's `sm` breakpoint of `40rem`, the list turns rows into cards. The card title links to the record. Selection and actions stay available. Users sort through **Sort by**.

### Choose what a card shows

By default, Halogen uses the record title column or the first text column without a badge. It takes the first badge, the first visible image column for the image at the card's start, and up to two eligible visible values after the title for metadata, which leaves images out.

Assigning a role switches to explicit placement, where [`card_image`](image-column.md#card_image) places an image column. In `OrderResource`, the order number becomes the title, the customer's name the description and the status the badge. Total and placement time fill the metadata slots. The shipping country stays in the row layout.

::include[../../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/1]{meta='title="src/admin/resources/orders.rs"'}

Hidden columns stay off cards. To keep scrolling rows on phones, call `Table::without_stacked_on_mobile`.

## Lay records out as cards

Use `Table::columns_layout` for cards at every width. Each product card shows up to three images and a `Stack` with the product name above its category. From `ContainerSize::Xs`, a `Split` places the price beside the stack. Open the `CollapsiblePanel` to see the SKU.

::include[../../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/2]{meta='title="src/admin/resources/products.rs"'}

Growing children share the split's spare width. `content_grid` starts with one card per row, then fits two at `Xl3` and three at `Xl5`. A numeric grid keeps a `14rem` minimum per card. Users can still manage columns and sort.

## Hide columns on narrow tables

Set `visible_from` on a column to use the table container's width. Wide rows scroll inside the table while headers stay below the panel bar. Selection, expansion and pinned columns stay at the start. To move record actions ahead of the data, set `record_actions_position` to `BeforeColumns` or `BeforeCells`.

## Head columns together

In the orders table, pass a `ColumnGroup` to `Table::column_group`. **Fulfilment** spans the destination and the shipment time. An unshipped order shows **Not yet**.

::include[../../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/3]{meta='preview="A Fulfilment heading over two columns, Ships to with each order’s country and Shipped at with 10263’s date and Not yet for the others."'}

You can align the heading and allow it to wrap. Hiding a member reduces the span. Moving columns can split the heading. Hiding every member removes it.

## Let users arrange their columns

Mark at least one column `toggleable()` to offer **Columns** under **View**. This `Table<Order>` function lets users toggle status and total. It opens a two-column modal and changes the default compact density to `Comfortable`.

::include[../../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/4]{meta='preview="Orders 10263, 10264 and 10265 with their statuses and dollar totals in comfortable rows, under a View button."'}

Use a dropdown or modal with one to four form columns. Users can hide, reorder, pin at the start and resize columns between 48 and 960 pixels. **Apply** commits their choices. **Reset layout** restores the declaration.

The browser remembers layouts per user, panel and resource. It discards missing column names and clears layouts on logout. [Saved views](saved-views.md) keep layouts on the server.

## Shade, border and tint rows

Use `heading` and `description` above the table or `column_borders()` for vertical rules. This product table shades alternate rows with `striped()`. The server calls `record_color_with` for each product and returns `Color::Danger` when stock falls below 30.

::include[../../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/5]

## Make a table read-only for some users

Pass a record-free ability to `Table::read_only_for`. Here `CatalogPolicy::reads_only` returns true for staff. `ProductPolicy` remains the resource policy. Staff can navigate and search the product names.

::include[../../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/6]{meta='title="src/admin/resources/products.rs"'}

Read-only users get no selection, reorder controls or table actions. Halogen suppresses empty-state and column actions and disables editable cells. Cell requests return `403`. Page header actions still use their own authorization.

## See also

- Reference: [Column basics](column-basics.md)
- How-to: [Search a table](search.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test tables](../testing/tables.md)
