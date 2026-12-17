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
  - concepts/authorization
filament: reorderable
---

Let admins arrange the store menu by dragging categories. Give `Category` an integer position and use that position for both the [resource list](index.md) and the storefront.

## Make the table reorderable

In `CategoryResource`, call `Table::without_pagination` so the list can show the complete order. Sort by `Category::position` alone and give `Table::reorderable` the same column.

::include[../../../rust/examples/shop/docs/tables/src/reordering.rs#tables/reordering/1]{meta='title="src/admin/resources/categories.rs"'}

**Binds to:** `i16`, `i32` or `i64`, or an `Option` of one. Shop uses `i32`. A nullable column, such as the `order_column` that a package keeps for its own rows, holds no position until the first reorder fills one for every record, and the database sorts its nulls first or last as its engine does. A text position fails compilation with “can't keep an order in a column of type `String`”.

Choose **Reorder records** to replace selection and row links with handles. Drag a handle or press `Space` or `Enter` to pick up a row. Move it with the arrow keys. Press `Space` or `Enter` to drop it, or `Escape` to cancel. A screen reader announces each step. **Finish reordering** restores the usual controls.

Dropping a row sends all route keys in display order to `POST /admin/categories/reorderings`. Positions start at 1. The list shows the move immediately and restores the prior order on failure.

## Decide who may reorder

Add `reorder` to the category policy. It takes `&User` alone and returns the `Access` decision from `keeps_catalog`. A missing ability fails compilation. The compiler suggests `pub fn reorder(user: &User)`.

::include[../../../rust/examples/shop/docs/tables/src/reordering.rs#tables/reordering/2]{meta='title="src/models/category.rs"'}

Users denied by the policy or restricted to a [read-only table](layout.md#make-a-table-read-only-for-some-users) see no reorder button. Their requests return `403`.

## Count positions down

For a ranking, set both the default sort and `Table::reorder_direction` to `SortDirection::Desc`. This `table` function gives the first category the number of categories and the last category position 1.

::include[../../../rust/examples/shop/docs/tables/src/reordering.rs#tables/reordering/3]

## What the panel checks at boot

Halogen checks that every record can appear in position order.

| Boot error | Fix |
|---|---|
| ``CategoryResource puts every one of its records in order, which one page shows: add `without_pagination()` or `client_side()` to the table`` | List every record on one page, with [`without_pagination`](pagination.md) or a [client-side table](client-side.md). |
| ``CategoryResource can't group its records and keep them in the order of `position`: remove `groups(..)` or `reorderable(..)` `` | Remove the table's groups. |
| ``CategoryResource keeps its order in `position`, so it lists its records by it: set `default_sort(..::position, SortDirection::Asc)` alone as the table's default sort`` | Sort by the position column alone, in the reorder direction. |
| ``CategoryResource's `reorder_direction(..)` orders nothing: add `reorderable(..)` to the table`` | Add `reorderable`, or remove the direction. |

Reorder related records in their own resource. A reorderable relation manager fails compilation. A [custom record store](../resources/record-stores.md) can't reorder through a model query.

## When the list's order is out of view

A search, filter, tab, group or user sort can hide records or rearrange them. The button stays disabled with the hint “Clear the search, filters and sort to reorder”.

Send each key in scope once. Missing or repeated keys and requests above `max_selectable_records` return `422` with an error on `keys`. A key outside the user's scope returns `404`.

If someone added or removed a record since the list loaded, Halogen writes nothing. The user sees “The list changed since it loaded. Reorder it again.”

## What the write guarantees

The server locks the records in one transaction so concurrent requests can't interleave positions. It updates only changed positions, a null among them, and sets `updated_at`. Query updates skip the model's `updating` hook and model events.

Halogen dispatches [`RecordUpdated`](../reference/events.md) with the old and saved position for each change. Listeners, activity logs and broadcasts can use those values.

## Run code around the write

Use `before_reorder` or `after_reorder` on the resource. Both receive the ordered records and the user inside the transaction. An error rolls back the reorder. Either hook requires `reorderable` at compile time.

Here `after_reorder` receives `&[Category]` with the saved positions. It sends a notification naming the category that opens the menu if the list has a first record.

::include[../../../rust/examples/shop/docs/tables/src/reordering.rs#tables/reordering/4]{meta='title="src/admin/resources/categories.rs"'}

## Show the same order on the store

In the storefront, return `laravel::Result<Vec<Category>>` from `menu`. Order the query by ascending position to match the first resource declaration.

::include[../../../rust/examples/shop/docs/tables/src/reordering.rs#tables/reordering/5]{meta='title="src/http/menu.rs"'}

## Test reordering

Use `panel.reorder::<CategoryResource>([3, 1, 2])` to submit route keys as the acting user. Check the saved positions, then try a staff user and check that the order survives denial. [Test tables](../testing/tables.md) covers setup.

## See also

- How-to: [Sort a table](sort.md)
- How-to: [Search and sort loaded records in the browser](client-side.md)
- Reference: [Policy methods](../users-and-access/policies.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test tables](../testing/tables.md)
