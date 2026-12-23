---
title: Board
description: Show records as cards in columns, and let your team move them from one to another.
type: how-to
related:
  - tables/layout
  - tables/calendar
  - tables/editable-columns
  - tables/reordering
api:
  rust: halogen::table::Board
  go: halogenhq.dev/halogen/table.Board
---

## Introduction

A board shows your records as cards, in columns by their status. Your team sees at a glance how many orders wait to be packed, and drags a card to the next column when one is done. Pass a board of the status to the table's :rust[`board`]:go[`Board`] method:

::include[../../rust/examples/shop/docs/tables/src/board.rs#tables/board/1]{meta='title="src/admin/resources/orders.rs" preview="Eight orders as cards in the columns Pending, Processing, Shipped, Delivered and Cancelled, each column with its count."'}

::include[../../go/examples/shop/docs/tables/board/admin/boards.go#tables/board/1]{meta='title="admin/orders.go"'}

The list still opens as rows. Your team chooses **Board** beside the filters, or under **Display** where the list is narrow, and a [saved view](tabs-and-saved-views.md#saved-views) remembers the choice. To link to the board, add `?layout=board` to the address of the list.

A card shows the table's columns, except the one that the board groups by. You may [choose what appears on a card](columns.md#cards) and where. The actions of a record are in the menu on its card.

To keep a card short, the board leaves out the label of a value that is clear without it, such as a name, and shows a date as its day and month. Pointing at the value shows both in full. A date with a format of its own keeps it.

The search, the filters and the tabs apply to the board too. A select filter on the board's own value hides the columns that it leaves out. The heading of a column counts its records, and more cards load as someone scrolls down.

## Choosing the columns

:::rust
Pass an enum column to `Board::new`. The board has a column for each value, in the order you declare the variants.
:::

:::go
Pass a pointer to the field to `table.NewBoard`, and the values to `Columns` in the order you want them. The field may hold text or a number. A board without any columns stops the panel from starting.
:::

If your team only cares about open orders, you may pass those values alone to the :rust[`columns`]:go[`Columns`] method:

::include[../../rust/examples/shop/docs/tables/src/board.rs#tables/board/columns]{meta='title="src/admin/resources/orders.rs" preview="Orders in three columns, Pending, Processing and Shipped."'}

::include[../../go/examples/shop/docs/tables/board/admin/boards.go#tables/board/columns]{meta='title="admin/orders.go"'}

An order with another status stays off the board. It's still in the rows.

If the field may be empty, the records without a value have a column of their own, before the others.

### Using a related record

You may also give each related record a column, such as each category of your products. Pass the foreign key and the name of the category to :rust[`Board::relationship`]:go[`Relationship`]:

::include[../../rust/examples/shop/docs/tables/src/board.rs#tables/board/relationship]{meta='title="src/admin/resources/products.rs" preview="Five products in the columns Bags, Headphones and Lighting."'}

::include[../../go/examples/shop/docs/tables/board/admin/boards.go#tables/board/relationship]{meta='title="admin/products.go"'}

The board shows the first 50 categories by name. The categories need a resource in the panel, and the user sees the ones that its policy lets them list.

## Styling the headings

To tell the columns apart, you may color their headings using the :rust[`colors`]:go[`EnumColors`] method. Each heading then starts with a dot:

::include[../../rust/examples/shop/docs/tables/src/board.rs#tables/board/colors]{meta='title="src/admin/resources/orders.rs" preview="Five columns with a colored dot before each heading, from amber for Pending to red for Cancelled."'}

::include[../../go/examples/shop/docs/tables/board/admin/boards.go#tables/board/colors]{meta='title="admin/orders.go"'}

:::rust
Here `OrderStatus::colors()` returns the color that each variant has in its `HasColor` implementation.
:::

:::go
`EnumColors` reads the color from the `Color` method of each status. To color some values only, pass pairs such as `table.ValueColor(models.OrderStatusPending, schema.ColorWarning)` to `Colors`.
:::

If you prefer icons, use the :rust[`icons`]:go[`EnumIcons`] method:

::include[../../rust/examples/shop/docs/tables/src/board.rs#tables/board/icons]{meta='title="src/admin/resources/orders.rs" preview="Five columns with a gray icon before each heading, such as a clock for Pending and a truck for Shipped."'}

::include[../../go/examples/shop/docs/tables/board/admin/boards.go#tables/board/icons]{meta='title="admin/orders.go"'}

If you use both, the icon takes the place of the dot and shows its color.

## Moving cards

Your team drags a card to another column, or opens the menu on the card and chooses the column under **Move to**. On a touch screen, the card has a handle to drag it by.

From the keyboard, Tab reaches the same handle. Space picks the card up, the arrow keys move it, Space puts it down and Escape returns it.

A move saves the value like an [editable column](editable-columns.md#saving-a-change). This means that:

- the form needs a field for the same value, or the panel doesn't start
- the field's rules check the value
- the user needs the :rust[`update`]:go[`Update`] ability for the record

If the server refuses the move, the card goes back and the user reads why. A user who may not update an order sees its card without a handle or **Move to**.

### Refusing a move

Some moves may be wrong even for a user who can edit the order. For example, only an admin should reopen an order that has been delivered. The :rust[`can_move_with`]:go[`CanMoveFunc`] method receives the record, the old value, the new value and the user:

::include[../../rust/examples/shop/docs/tables/src/board.rs#tables/board/can-move]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/board/admin/boards.go#tables/board/can-move]{meta='title="admin/orders.go"'}

Halogen asks this function after the policy. It also asks it when someone changes the status in a [select column](editable-columns.md#select-column), but not when they save the edit form. If the rule must hold there too, put it in the policy.

## Ordering the cards

The cards follow the sort of the list. If the table is [reorderable](reordering.md), your team may also drag a card up or down in its column. This works while the list is in its own order.

:::rust
Such a board needs a column for every value, so don't combine it with `columns`.
:::

:::go
Such a board needs a column for every value.
:::

Since each column loads its own cards, a board can't be combined with [cursor pagination or infinite scrolling](sorting-and-pagination.md#paginating-large-tables).

## Available methods

| Option | Rust | Go | Does |
|---|---|---|---|
| Board | `board` on the table | `Board` on the table | Offer a board beside the rows. |
| Value | `Board::new` | `NewBoard` | Choose the value that a card's column stands for. |
| Columns | `columns` | `Columns` | Choose the values that have a column, and their order. |
| Related record | `Board::relationship` | `Relationship` | Give each related record a column. |
| Colors | `colors` | `Colors`, `EnumColors`, `ValueColor` | Color the headings. |
| Icons | `icons` | `Icons`, `EnumIcons`, `ValueIcon` | Show an icon in the headings. |
| Moves | `can_move_with` | `CanMoveFunc` | Allow or refuse a move. |
