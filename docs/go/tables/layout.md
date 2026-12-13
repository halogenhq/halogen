---
title: Lay out a table on every screen
description: Configure mobile cards, card grids, responsive columns, grouped headers, user layouts and read-only tables.
type: how-to
related:
  - tables/column-basics
  - tables/empty-state
  - tables/saved-views
  - panels/layout
  - testing/browser-tests
prerequisites:
  - tables
filament: stackedOnMobile
---

Arrange records for the available screen and let users keep a column layout suited to their work.

Before you start, declare a resource and its table as described in [Tables, queries and filters](index.md).

## Show records as cards on a phone

Below the window's `sm` breakpoint, 40rem, rows become cards. Call `CardTitle`, `CardDescription`, `CardBadge` and `CardMeta` on columns to place values deliberately. The title carries the record link.

### Choose what a card shows

Without explicit roles, the record-title column supplies the heading, falling back to the first non-badge text column. The first badge supplies its badge; the first two eligible visible values after the title supply metadata. Images are excluded from that fallback.

Any explicit role selects explicit placement. Hidden columns stay off cards. Selection and record actions remain reachable; **Sort by** replaces header clicks. Call `WithoutStackedOnMobile` to keep scrolling rows on phones.

::include[../../../go/examples/shop/docs/tables/layout/admin/orders.go#tables/layout/1]{meta='title="admin/orders.go"'}

## Lay records out as cards

Pass columns, and `table.NewSplit`, `table.NewStack` and `table.NewPanel` layouts of them, to `ColumnsLayout`. A split places its children beside each other from the container size that `From` names, and lets growing children share spare space. A stack places them vertically. A panel can be `Collapsible` or `Collapsed`. The layout's columns join the table's columns, so the column manager and the sort menu keep working.

Use `ContentGrid` for several cards per line, as many as fit at 14rem each, or `ResponsiveContentGrid` with a `schema.Responsive` for explicit container sizes.

::include[../../../go/examples/shop/docs/tables/layout/cards/products.go#tables/layout/2]{meta='title="admin/products.go"'}

## Hide columns on narrow tables

Use a column's `VisibleFrom` against the table's container width. Wide tables scroll inside their frame and keep headers beneath the panel bar. Selection, expansion and pinned columns remain at the start. Record actions stay at their configured edge. `RecordActionsPosition` accepts `schema.RecordActionsPositionBeforeColumns` or `schema.RecordActionsPositionBeforeCells` when actions belong before data.

## Head columns together

Pass a `table.NewColumnGroup` to `Table.ColumnGroup` for a shared heading over its columns, which join the table after its other columns. Choose its `Alignment`, and allow `WrapHeader` when necessary. Hidden columns reduce the span; moving members can split it, and hiding every member removes the heading.

::include[../../../go/examples/shop/docs/tables/layout/admin/orders.go#tables/layout/3]{meta='title="admin/orders.go"'}

## Let users arrange their columns

A `Toggleable` column enables **Columns** inside **View**. Users can choose visibility, order, start pins and widths between 48 and 960 pixels. Changes wait for **Apply**; **Reset layout** returns to the declaration.

The manager can be a dropdown or a modal, with `ColumnManagerLayout`, and one to four form columns, with `ColumnManagerColumns`. Density is compact by default; `Density(schema.TableDensityComfortable)` changes rows. Layouts are remembered per user, panel and resource, cleared on logout, and stripped of absent column names. Saved views store layouts on the server.

::include[../../../go/examples/shop/docs/tables/layout/admin/orders.go#tables/layout/4]{meta='title="admin/orders.go"'}

## Shade, border and tint rows

Give the table a `Heading` and supporting `Description`. Use `Striped` for alternate shading and `ColumnBorders` for vertical separators. `RecordColorFunc` computes a row or card tint from each record on the server, one of the design system's colors so that it keeps its contrast in both themes, or `""` to leave the row as it is.

::include[../../../go/examples/shop/docs/tables/layout/cards/products.go#tables/layout/5]{meta='title="admin/products.go"'}

## Make a table read-only for some users

Pass a record-free policy ability to `ReadOnlyFor`. Users it allows can read, navigate and refine the list, but receive no selection, table action, header action or reorder controls. The table's schema carries `readOnly`, editable cells are disabled, and empty-state and column actions are left out.

Cell writes return `403`. Record actions may still be offered by View or Edit headers, and actions on no record by page headers, subject to their own authorization. The ability is checked on each request.

::include[../../../go/examples/shop/docs/tables/layout/readonly/products.go#tables/layout/6]{meta='title="admin/products.go"'}

## See also

- Reference: [TextColumn](text-column.md)
- How-to: [Design the empty state](empty-state.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test tables](../testing/tables.md)
