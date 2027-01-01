---
title: Board
description: Show records as cards in columns, and let your team move them from one to another.
---

## Introduction

A board shows your records as cards, with a column for each status. Your team sees how many orders wait to be packed, and moves a card to the next column when one is done. Pass a board of the status to the table's :rust[`board`]:go[`Board`]:php[`board`] method:

::include[../../rust/examples/shop/docs/tables/src/board.rs#tables/board/1]{meta='title="src/admin/resources/orders.rs" preview="Eight orders as cards in the columns Pending, Processing, Shipped, Delivered and Cancelled, each column with its count."'}

::include[../../go/examples/shop/docs/tables/board/admin/resource.go#tables/board/1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Tables/Board/OrderResource.php#tables/board/1]{meta='title="app/Admin/OrderResource.php"'}

The list still opens as rows. Your team chooses **Board** in the toolbar, or under **Display** where the list is narrow. A [saved view](tabs-and-saved-views.md#saved-views) remembers the choice. To link to the board, add `?layout=board` to the address of the list.

The heading of a column counts its records, and more cards load as someone scrolls down.

The search, the filters and the tabs apply to the board too. If someone filters by the status itself with a [select filter](filters.md#select-filter), the board shows only the columns they chose.

## Choosing the columns

:::rust
Pass an enum column to `Board::new`. The board has a column for each value, in the order you declare the variants.
:::

:::go
Pass a pointer to the field to `table.NewBoard`, and the values to `Columns` in the order you want them. The field may hold text or a number. A board without any columns stops the panel from starting.
:::

:::php
If your model casts the column to an enum, `Board::enum` gives a column to each case, in the order you declare them. For text or a number, use `Board::make` and pass the headings to its `columns` method, as in `->columns(['small' => 'Small', 'large' => 'Large'])`.
:::

If your team only cares about open orders, you may show those columns alone using :rust[`columns`]:go[`Columns`]:php[`only`]:

::include[../../rust/examples/shop/docs/tables/src/board.rs#tables/board/columns]{meta='title="src/admin/resources/orders.rs" preview="Orders in three columns, Pending, Processing and Shipped."'}

::include[../../go/examples/shop/docs/tables/board/admin/boards.go#tables/board/columns]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/board.php#tables/board/columns]{meta='title="app/Admin/OrderResource.php"'}

An order with another status is still in the rows, but not on the board.

:::rust
If the field may be empty, the records without a value have a column of their own, before the others.
:::

:::go
If the field may be empty, the records without a value have a column of their own, before the others.
:::

:::php
If the column may be empty, add the `nullable` method. The records without a value then have a column of their own, before the others.
:::

### Using a related record

You may also give each related record a column, such as each category of your products. Pass :rust[the foreign key and the name of the category]:go[the foreign key and the name of the category]:php[the category's name, as in `$product->category->name`,] to :rust[`Board::relationship`]:go[`Relationship`]:php[`Board::relationship`]:

::include[../../rust/examples/shop/docs/tables/src/board.rs#tables/board/relationship]{meta='title="src/admin/resources/products.rs" preview="Five products in the columns Bags, Headphones and Lighting."'}

::include[../../go/examples/shop/docs/tables/board/admin/boards.go#tables/board/relationship]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/board.php#tables/board/relationship]{meta='title="app/Admin/ProductResource.php"'}

The categories need a resource in the panel, and the user sees the ones that it lets them list. By default, the board shows the first 50 by name. You may change this number using the :rust[`options_limit`]:go[`OptionsLimit`]:php[`optionsLimit`] method.

## Styling the headings

To tell the columns apart, you may give each heading a colored dot. :rust[The `colors` method takes a color for each value]:go[The `EnumColors` method reads the colors of the enum]:php[`Board::enum` reads the colors of the enum]:

::include[../../rust/examples/shop/docs/tables/src/board.rs#tables/board/colors]{meta='title="src/admin/resources/orders.rs" preview="Five columns with a colored dot before each heading, from amber for Pending to red for Cancelled."'}

::include[../../go/examples/shop/docs/tables/board/admin/boards.go#tables/board/colors]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/board.php#tables/board/colors]{meta='title="app/Admin/OrderResource.php"'}

:::rust
Here `OrderStatus::colors()` returns [the colors of the enum](../resources/enums.md#choosing-the-colors).
:::

:::php
The [enums page](../resources/enums.md#choosing-the-colors) shows how to give each case a color. For other columns, or to change a color, pass the colors by value to the `colors` method, as in `['pending' => Color::Warning]`.
:::

:::go
The [enums page](../resources/enums.md#choosing-the-colors) shows how to give each status a color. To color some values only, pass pairs such as `table.ValueColor(models.OrderStatusPending, schema.ColorWarning)` to `Colors`.
:::

If you prefer icons, use :rust[`icons`]:go[`EnumIcons`]:php[`icons`, unless your enum [has its own](../resources/enums.md#choosing-the-icons)]:

::include[../../rust/examples/shop/docs/tables/src/board.rs#tables/board/icons]{meta='title="src/admin/resources/orders.rs" preview="Five columns with a gray icon before each heading, such as a clock for Pending and a truck for Shipped."'}

::include[../../go/examples/shop/docs/tables/board/admin/boards.go#tables/board/icons]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/board.php#tables/board/icons]{meta='title="app/Admin/OrderResource.php"'}

If you use both, the icon takes the place of the dot and shows its color.

## What a card shows

A card shows the table's columns, except the one that the board groups by. You may [choose what appears on a card](columns.md#cards) and where. Its menu holds every action of the record. To tint a card by its record, [color its row](layout.md#coloring-a-row).

To save space, a card leaves out the label of a value that is clear without it, such as a name. It keeps the label of a plain number, of an icon, and of two values that look alike, such as two dates.

A date appears as its day and month, with the year if it isn't this one. Your team may hover over it to read the whole date and time. On a touch screen, they find both on the record's page or in the rows. If you give the date a [format of its own](text-column.md#time), the card uses that format.

## Moving cards

Your team may move a card in three ways:

- Drag it to another column. On a touch screen, drag it by its handle.
- Open the menu on the card and choose a column under **Move to**.
- [Go to the card with the arrow keys](#using-the-keyboard) and press Tab until its handle has the focus. Space picks the card up, the arrow keys move it, Space puts it down and Escape returns it.

A move saves the value like an [editable column](editable-columns.md#saving-a-change). This means that:

- the form needs a field for the same value, or the panel doesn't start
- the field's rules check the value
- the user needs the :rust[`update`]:go[`Update`]:php[`update`] ability for the record

If the server refuses the move, the card goes back and the user reads why. A user who may not update an order can't drag its card, and has no **Move to** in its menu.

If the search, the tab or a filter leaves out the moved record, its card disappears and a message says where it went.

### Refusing a move

Some moves may be wrong even for a user who can edit the order. For example, only an admin should reopen an order that has been delivered. You may refuse a move using :rust[`can_move_with`]:go[`CanMoveFunc`]:php[`canMoveUsing`]. Your function receives :rust[the record, the old value, the new value and the user]:go[the record, the old value, the new value and the user]:php[the record as it's stored, the new value and the user]:

::include[../../rust/examples/shop/docs/tables/src/board.rs#tables/board/can-move]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/board/admin/boards.go#tables/board/can-move]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/board.php#tables/board/can-move]{meta='title="app/Admin/OrderResource.php"'}

:::php
Return `true` or `false` if the user doesn't need a reason.
:::

Halogen asks the policy first, then this function. It also asks the function when someone changes the status in a [select column](editable-columns.md#select-column).

:::warning
Halogen doesn't ask this function when someone saves the edit form. If the rule must hold there too, put it in the policy.
:::

## Using the keyboard

Press Tab to enter the board. The focus lands on a card, and the arrow keys take it from there:

| Keys | What happens |
|---|---|
| Up, Down | Moves to the card above or below. |
| Left, Right | Moves to the nearest card of the next column that has any. |
| `Home`, `End` | Moves to the first or last card of the column. |
| `Enter` | Opens the record. |
| Space, `X` | Selects the card, if the table has actions for selected records. |
| Tab | Moves to the link, the menu and the handle of the card. |

Tab skips the controls of the cards that don't have the focus. The [keyboard shortcuts](../actions/index.md#adding-a-keyboard-shortcut) of your actions run on the focused card too.

A screen reader announces the heading of each column, and the title and facts of each card.

## Selecting cards

If the table has [actions for selected records](../resources/listing-records.md#choosing-actions-for-a-row-or-selection), each card has a checkbox, which appears as the pointer reaches the card. On a touch screen, choose **Select** in the menu of the first card.

A bar with the actions then appears below the cards. From there, your team may also select every card that the board shows, then every record that matches the list.

## Ordering the cards

The cards follow the sort of the list. If the table is [reorderable](reordering.md), your team may also drag a card up or down in its column. This works while nobody has sorted the list in another way.

:::rust
Such a board needs a column for every value, so don't combine it with `columns`.
:::

:::go
Such a board needs a column for every value.
:::

:::php
Such a board needs a column for every value, so don't combine it with `only`.
:::

Since each column loads its own cards, a board can't be combined with [cursor pagination or infinite scrolling](sorting-and-pagination.md#paginating-large-tables).

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Board | `board` on the table | `Board` on the table | `board` on the table | Offer a board beside the rows. |
| Value | `Board::new` | `NewBoard` | `Board::make`, `Board::enum` | Choose the value that a card's column stands for. |
| Columns | `columns` | `Columns` | `only`, `columns` | Choose the values that have a column, and their order. |
| Empty value | | | `nullable` | Give the records without a value a column. |
| Related record | `Board::relationship` | `Relationship` | `Board::relationship` | Give each related record a column. |
| Number of related records | `options_limit` | `OptionsLimit` | `optionsLimit` | Change how many related records have a column. |
| Colors | `colors` | `Colors`, `EnumColors`, `ValueColor` | `colors` | Color the headings. |
| Icons | `icons` | `Icons`, `EnumIcons`, `ValueIcon` | `icons`, `withoutIcons` | Show an icon in the headings. |
| Moves | `can_move_with` | `CanMoveFunc` | `canMoveUsing` | Allow or refuse a move. |
