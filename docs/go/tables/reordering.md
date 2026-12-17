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

Let the shop's admins drag the categories into the order of the store's menu, and keep that order in each category's `position` column.

Before you start, declare a resource and its table as [Tables, queries and filters](index.md) shows, and give the model an integer column for the position. Shop's `Category` has `Position int32`.

## Make the table reorderable

`Table.Reorderable` takes a pointer to the position's field. The table lists its records by that column, all on one page, since the user orders the whole list.

::include[../../../go/examples/shop/docs/tables/reordering/admin/categories.go#tables/reordering/1]{meta='title="admin/categories.go"'}

The list's toolbar shows **Reorder records**. It turns each row's leading cell into a handle and sets the selection and the row links aside, and **Finish reordering** brings them back. A pointer drags a row by its handle. From the keyboard, `Space` or `Enter` on a handle picks the row up, the arrow keys move it, `Space` or `Enter` drops it and `Escape` puts it back, and a screen reader announces each step.

When a row drops, the list shows the order at once and sends the route key of every record, in that order, to `POST /admin/categories/reorderings`. The first record takes position 1, the next 2, and so on. If the server refuses, the list returns to the order it had.

**Binds to:** a field of an integer type, signed or unsigned, or a pointer to one for a nullable column. A nullable column, such as the `order_column` that a package keeps for its own rows, holds no position until the first reorder fills one for every record, and the database sorts its nulls first or last as its engine does. Any other type doesn't compile:

```text
string does not satisfy table.Position (string missing in ~int | ~int8 | ~int16 | ~int32 | ~int64 | ~uint | ~uint8 | ~uint16 | ~uint32 | ~uint64 | *int | *int8 | *int16 | *int32 | *int64 | *uint | *uint8 | *uint16 | *uint32 | *uint64)
```

## Decide who may reorder

Set the policy's `Reorder` to an ability that takes no record. A reorderable table whose policy leaves it out fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's categories resource: its table is reorderable, which its policy's Reorder decides who may do: set Reorder to the application's ability
```

::include[../../../go/examples/shop/policies/policies.go#tables/reordering/2]{meta='title="policies/policies.go"'}

A user whom the policy denies sees no **Reorder records**, and the server answers their request with `403`. A table that `ReadOnlyFor` makes read-only for the user does the same.

## Count positions down

`ReorderDirection(table.SortDirectionDesc)` gives the first record the highest position, as in a ranking read from the top down. The default sort follows the direction.

::include[../../../go/examples/shop/docs/tables/reordering/admin/categories.go#tables/reordering/3]{meta='title="admin/categories.go"'}

The first of `count` records then takes position `count`, and the last takes 1.

## What the panel checks at boot

The panel refuses to boot when a reorderable table can't show the whole order. Each error follows `laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's categories resource: its table:`.

| Boot error | Fix |
|---|---|
| `a reorderable table shows every record on one page: add WithoutPagination or ClientSide` | List every record on one page, with [`WithoutPagination`](pagination.md#show-every-record-on-one-page) or a [browser table](client-side.md). |
| `a grouped table cannot be reordered: remove Groups or Reorderable` | Remove the table's groups. |
| `it keeps its order in the position column, so it lists its records by it: set DefaultSortBy(table.NewSort(&...position, table.SortDirectionAsc)) alone as its default sort` | Sort by the position column alone, in the reorder direction. |
| `its ReorderDirection orders nothing: add Reorderable to the table` | Add `Reorderable`, or remove the direction. |

A relation manager's table can't be reorderable either, and its boot error says `its table is Reorderable, which orders every record of the related resource's scope`: reorder the related records in their own resource. A [table source](custom-data.md) and a [record store](../resources/record-stores.md) can't take it, since the positions are written through the model's query.

## When the list's order is out of view

**Reorder records** is disabled while the list has a search, a filter, a tab, a group or a sort of the user's, with the hint **Clear the search, filters and sort to reorder**. Each of them hides records or shows them in another order, and the server writes the position of every record.

The request names every record of the resource's scope once. The server refuses:

- no keys, a repeated key, or more keys than the table's `MaxSelectableRecords`, with `422` and an error on `keys`;
- a key that matches no record of the user's scope, with `404`;
- a list whose records changed since it loaded, because someone added or deleted one, so the keys name fewer or more records than the scope holds. Nothing is written, and the user sees **The list changed since it loaded. Reorder it again.**

## What the write guarantees

The server locks the listed records and writes their positions in one transaction, so two users who reorder at once can't interleave their positions. It writes only the positions that change, a null among them.

Each position is written with an update query on the model, since a list's order isn't an edit of the record, so no model hook runs. Halogen dispatches its [`RecordUpdated` event](../reference/events.md) for each record whose position changed, with the position before and after, so the activity log, the panel's broadcasts and your listeners see the change.

## Run code around the write

The resource's `BeforeReorder` and `AfterReorder` run code in the same transaction. Each takes the context and the records in their new order. `BeforeReorder` runs before any position is written, and `AfterReorder` once every position is written and dispatched. An error from either rolls the whole reorder back. Either one without `Reorderable` on the table fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's categories resource: it has a reorder hook, but its table isn't reorderable: make it Reorderable, or drop BeforeReorder and AfterReorder
```

Shop's categories pass `topLevelFirst` to `BeforeReorder`, which answers an order that puts a subcategory first with `403` and the reason. `announceFirst`, their `AfterReorder`, tells the admin the menu's first category in a toast.

::include[../../../go/examples/shop/admin/category_menu.go#tables/reordering/4]{meta='title="admin/category_menu.go"'}

## Show the same order on the store

Order the store's own queries by the column, so the menu lists the categories as the team arranged them.

::include[../../../go/examples/shop/docs/tables/reordering/http/menu.go#tables/reordering/5]{meta='title="http/menu.go"'}

## Test reordering

`halogentest.Reorder(browser, "/admin/categories", "3", "1", "2")` posts those route keys in that order, as the user that the browser acts as, and returns the response to assert, such as `AssertForbidden` for a staff member. Shop's `admin/lists_test.go` checks both of the categories' hooks, and [Test tables](../testing/tables.md) sets the panel's tests up.

## See also

- How-to: [Sort a table](sort.md)
- How-to: [Search and sort loaded records in the browser](client-side.md)
- Reference: [Policy methods](../users-and-access/policies.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test tables](../testing/tables.md)
