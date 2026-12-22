---
title: Board
description: Show records as cards in columns by status or relation, and move them by dragging.
type: how-to
related:
  - tables/layout
  - tables/editable-cells
  - tables/reordering
---

Give the warehouse a board of orders by status beside the list. Users pick **Board** under **View**, and saved views remember it.

::include[../../rust/examples/shop/docs/tables/src/board.rs#tables/board/1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/board/admin/boards.go#tables/board/1]{meta='title="admin/orders.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Column | `Board::new` | `NewBoard` | Group by a text, number or enum column. |
| Relation | `Board::relationship` | `Relationship` | Show a column for each of the first 50 related records the user may list. |
| Columns | `columns` | `Columns` | Choose the values and their order. |
| Look | `colors`, `icons` | `Colors`, `Icons` | Color a column's heading and give it an icon. |
| Move rule | `can_move_with` | `CanMoveFunc` | Allow or refuse a move between two values. |

Cards use the table's [card roles](column-basics.md#cards). Search, filters and tabs narrow every column. Each column counts its records and loads more as it scrolls. A nullable column starts with the records that have no value.

## Choose the columns

:rust[Every value of the enum gets a column by default.]:go[List the values. A board without columns fails at boot.] Records with any other value stay off the board.

::include[../../rust/examples/shop/docs/tables/src/board.rs#tables/board/2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/board/admin/boards.go#tables/board/2]{meta='title="admin/orders.go"'}

Use a relation to get a column for each category.

::include[../../rust/examples/shop/docs/tables/src/board.rs#tables/board/3]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/board/admin/boards.go#tables/board/3]{meta='title="admin/products.go"'}

## Move cards

A move saves through the form's field of the same name, as an [editable cell](editable-cells.md) does. The form needs that field. The server checks the policy's :rust[`update`]:go[`Update`] ability, the field's access and rules, and the record's version. A refused card goes back and the user reads why.

Users drag a card, or focus its handle and use the keyboard: Space picks it up, the arrow keys move it, Space drops it and Escape puts it back.

Refuse some moves with a rule. It runs after the policy, on the locked record, and also covers a select column of the same attribute. The edit form doesn’t ask it, so keep a rule that must always hold in the policy.

::include[../../rust/examples/shop/docs/tables/src/board.rs#tables/board/4]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/board/admin/boards.go#tables/board/4]{meta='title="admin/orders.go"'}

## Order cards in a column

Cards follow the list's sort. In a [reorderable](reordering.md) table, users also drag a card up or down its column while the list is in its own order. Such a board needs a column for every value.
