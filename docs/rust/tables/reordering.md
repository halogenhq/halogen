---
title: Let users reorder records
description: Let authorized users drag a table's rows into order and store each record's position in an integer column.
type: how-to
related:
  - tables/sort
  - tables/client-side
  - users-and-access/policies
  - testing/tables
prerequisites:
  - users-and-access/authorization
filament: reorderable
---

Let the shop's admins drag the categories into the order of the store's menu, and keep that order in each category's `position` column. You need a resource with a table, as [Tables, queries and filters](index.md) shows, and an integer column on the model. Shop's `Category` has `position: i32`.

## Make the table reorderable

In `CategoryResource`'s `table`, call `Table::reorderable` with the position column. The table lists every record on one page, through `Table::without_pagination`, since the user orders the whole list. Its default sort is the position column alone.

::include[../../../rust/examples/shop/docs/tables/src/reordering.rs#tables/reordering/1]{meta='title="src/admin/resources/categories.rs"'}

The list's toolbar shows **Reorder records**. It turns each row's leading cell into a handle, and sets the selection and the row links aside until **Finish reordering**. A pointer drags a row by its handle. From the keyboard, `Space` or `Enter` on a handle picks the row up, the arrow keys move it, `Space` or `Enter` drops it and `Escape` puts it back. A screen reader announces each step. A list that shows its records [as cards](layout.md#show-records-as-cards-on-a-phone) offers no **Reorder records**.

When a row drops, the list shows the order at once and sends every route key, in that order, to `POST /admin/categories/reorderings`. The first record takes position 1, the next 2, and so on. If the server refuses, the list returns to the order it had.

**Binds to:** an `i16`, `i32` or `i64` column, or an `Option` of one. A nullable column, such as the `order_column` that a package keeps for its own rows, holds no position until the first reorder fills one for every record. Until then, the database sorts its nulls first or last as its engine does. Any other type fails to compile with “can't keep an order in a column of type `String`”.

## Decide who may reorder

Add `reorder` to the category policy. It takes the `&User` alone and returns what `keeps_catalog` decides, which allows admins and denies anyone else with the reason. It may return `bool`, `Access` or a `laravel::Result` of either, and may be `async`.

::include[../../../rust/examples/shop/docs/tables/src/reordering.rs#tables/reordering/2]{meta='title="src/models/category.rs"'}

A resource whose table is reorderable fails to compile without it, and the compiler's note names `pub fn reorder(user: &User)`. A user whom the policy denies sees no **Reorder records**, and the server answers their request with `403`. A table that `read_only_for` makes [read-only](layout.md#make-a-table-read-only-for-some-users) for the user does the same.

## Count positions down

For a ranking read from the top down, set both the default sort and `Table::reorder_direction` to `SortDirection::Desc`. The first of the categories then takes the highest position, their count, and the last takes 1.

::include[../../../rust/examples/shop/docs/tables/src/reordering.rs#tables/reordering/3]

## What the panel checks at boot

The panel refuses to boot when a reorderable table can't show the whole order, and reports every problem at once.

| Boot error | Fix |
|---|---|
| ``CategoryResource puts every one of its records in order, which one page shows: add `without_pagination()` or `client_side()` to the table`` | List every record on one page, with [`without_pagination`](pagination.md) or a [client-side table](client-side.md). |
| ``CategoryResource can't group its records and keep them in the order of `position`: remove `groups(..)` or `reorderable(..)` `` | Remove the table's groups. |
| ``CategoryResource keeps its order in `position`, so it lists its records by it: set `default_sort(..::position, SortDirection::Asc)` alone as the table's default sort`` | Sort by the position column alone, in the reorder direction. |
| ``CategoryResource's `reorder_direction(..)` orders nothing: add `reorderable(..)` to the table`` | Add `reorderable`, or remove the direction. |

Reorder related records in their own resource: a relation manager's reorderable table fails to compile with “a relation manager's table can't keep its records' order”. A [lens](../../resources/lenses.md) can't reorder the records either, since it holds some of the resource's. A [record store](../../resources/record-stores.md) refuses `reorderable`, which writes the positions through a model's query.

## When the list's order is out of view

**Reorder records** is disabled while the list has a search, a filter, a tab or a sort of the user's, with the hint **Clear the search, filters and sort to reorder**. Each of them hides records or shows them in another order, and the server writes the position of every record.

The request names every record of the resource's scope once. The server refuses:

- no keys, a repeated key, or more keys than the table's `max_selectable_records`, 1,000 by default, with `422` and an error on `keys`;
- a key that matches no record of the user's scope, with `404`;
- a position that doesn't fit the column's integer type, with `422`;
- a list whose records changed since it loaded, because someone added or deleted one. Nothing is written, and the user sees **The list changed since it loaded. Reorder it again.** in a toast over the list's fresh rows.

## What the write guarantees

The server locks the listed records and writes their positions in one transaction, so two users who reorder at once can't interleave their positions. It writes only the positions that change, a null among them, and the update sets `updated_at`.

Each position is written with an update query on the model, since a list's order isn't an edit of the record, so no model hook runs. Halogen dispatches [`RecordUpdated`](../reference/events.md#write-events) for each record whose position changed, with the position before and after. The activity log, the panel's broadcasts and your listeners see the change.

## Run code around the write

The resource's `before_reorder` and `after_reorder` hooks run in the same transaction. Each takes the records in their new order and the user. `before_reorder` runs before any position is written, and `after_reorder` once every position is written and dispatched, with the saved positions. An error from either rolls the whole reorder back. Either one without `reorderable` in `table()` fails to compile.

Here `after_reorder` receives `&[Category]` and toasts the name of the category that opens the menu.

::include[../../../rust/examples/shop/docs/tables/src/reordering.rs#tables/reordering/4]{meta='title="src/admin/resources/categories.rs"'}

## Show the same order on the store

Order the store's own queries by the column, ascending as the resource's default sort, so the menu lists the categories as the team arranged them.

::include[../../../rust/examples/shop/docs/tables/src/reordering.rs#tables/reordering/5]{meta='title="src/http/menu.rs"'}

## Test reordering

`app.halogen().reorder::<CategoryResource>([3, 1, 2])` posts those route keys in that order, as the list does when a row drops. Send it `acting_as` a user, then check the saved positions, or `assert_status(403)` for a staff member and the order unchanged. [Test tables](../testing/tables.md) sets the panel's tests up.

## See also

- How-to: [Sort a table](sort.md)
- How-to: [Search and sort loaded records in the browser](client-side.md)
- Reference: [Policy methods](../../users-and-access/policies.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test tables](../testing/tables.md)
