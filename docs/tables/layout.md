---
title: Table layout
description: Arrange rows, responsive cards and column headings, and choose what to offer on an empty list.
type: how-to
related:
  - tables/column-basics
  - tables/icon-column
  - tables/editable-cells
---

Choose the facts a customer service agent needs when the orders list fits only one card across.

::include[../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/layout/admin/orders.go#tables/layout/1]{meta='title="admin/orders.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Table text | `heading`, `description` | `Heading`, `Description` | Add a heading and a line below it. |
| Narrow rows | `without_stacked_on_mobile` | `WithoutStackedOnMobile` | Keep rows and scroll sideways on phones. |
| Cards | `columns_layout`, `content_grid` | `ColumnsLayout`, `ContentGrid`, `ResponsiveContentGrid` | Lay out each record and set how many cards fit across. |
| Side by side | `Split`, `from` | `NewSplit`, `From` | Stack parts until the card reaches a chosen width. |
| Vertical stack | `Stack`, `alignment` | `NewStack`, `Alignment` | Arrange parts vertically and align them across the stack. |
| Details | `CollapsiblePanel`, `collapsible`, `collapsed` | `NewPanel`, `Collapsible`, `Collapsed` | Put details on their own surface and optionally start it closed. |
| Shared heading | `column_group`, `ColumnGroup`, `alignment`, `wrap_header` | `ColumnGroup`, `NewColumnGroup`, `Alignment`, `WrapHeader` | Center a heading over several columns or change its alignment and wrapping. |
| Column manager | `column_manager_layout`, `column_manager_columns` | `ColumnManagerLayout`, `ColumnManagerColumns` | Choose a popover or modal with one to four columns. |
| Spacing | `density` | `Density` | Start with compact or comfortable row spacing. |
| Actions | `record_actions_position` | `RecordActionsPosition` | Move actions from the end to before the data columns or before the selection checkbox. |
| Lines and shading | `striped`, `column_borders`, `record_color_with` | `Striped`, `ColumnBorders`, `RecordColorFunc` | Shade alternate rows, separate columns or tint a record by its state. |
| Read-only access | `read_only_for` | `ReadOnlyFor` | Remove selection and table actions for users the ability allows. |

## Lay out a catalog

The default narrow layout stacks label and value pairs. Assign [card roles](column-basics.md#cards) to show a subset. For a catalog that always uses cards, put the price beside the product name and let staff expand the SKU.

::include[../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/2]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/layout/cards/products.go#tables/layout/2]{meta='title="admin/products.go"'}

## Arrange a wide table

::include[../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/3]{meta='preview="A Fulfilment heading over two columns, Ships to with each order’s country and Shipped at with 10263’s date and Not yet for the others."'}

::include[../../go/examples/shop/docs/tables/layout/admin/orders.go#tables/layout/3]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/4]{meta='preview="Orders 10263, 10264 and 10265 with their statuses and dollar totals in comfortable rows, under a View button."'}

::include[../../go/examples/shop/docs/tables/layout/admin/orders.go#tables/layout/4]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/5]

::include[../../go/examples/shop/docs/tables/layout/cards/products.go#tables/layout/5]{meta='title="admin/products.go"'}

A read-only table can still link to a record. Check the actions available on the record’s own pages separately.

::include[../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/6]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/layout/readonly/products.go#tables/layout/6]{meta='title="admin/products.go"'}

## Empty state

| Option | Rust | Go | Does |
|---|---|---|---|
| Message | `empty_state_heading`, `empty_state_description`, `empty_state_icon` | `EmptyStateHeading`, `EmptyStateDescription`, `EmptyStateIcon` | Explain what belongs here. |
| First step | `empty_state_action` | `EmptyStateAction` | Offer a list header action registered with :rust[`index_header_actions`]:go[`IndexHeaderActions`]. |
| Custom content | `empty_state` | `EmptyState` | Draw the empty state with a component of your own. |

::include[../../rust/examples/shop/docs/tables/src/layout/empty_state.rs#tables/layout/empty-state-1]{meta='title="src/admin/resources/products.rs" preview="An empty product list under its Name header, with a package icon, No products in the catalog and Products show here once an admin adds them."'}

::include[../../go/examples/shop/docs/tables/layout/empty-state/admin/products.go#tables/layout/empty-state-1]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/tables/src/layout/empty_state.rs#tables/layout/empty-state-2]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/layout/empty-state/action/products.go#tables/layout/empty-state-2]{meta='title="admin/products.go"'}

### Show a catalog guide

::include[../../rust/examples/shop/docs/tables/src/layout/empty_state.rs#tables/layout/empty-state-3]{meta='title="src/admin/components/catalog_empty.rs"'}

::include[../../go/examples/shop/docs/tables/layout/empty-state/component/catalog_empty.go#tables/layout/empty-state-3]{meta='title="admin/catalog_empty.go"'}

::include[../../rust/examples/shop/docs/tables/src/layout/empty_state.rs#tables/layout/empty-state-4]

::include[../../go/examples/shop/docs/tables/layout/empty-state/component/catalog_empty.go#tables/layout/empty-state-4]{meta='title="admin/products.go"'}
