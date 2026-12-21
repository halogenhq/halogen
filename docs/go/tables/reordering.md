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

Let the shop's admins drag the categories into the order of the store's menu, and keep that order in each category's `position` column. You need a resource with a table, as [Tables, queries and filters](index.md) shows, and an integer column on the model. Shop's `Category` has `Position int32`.

## Make the table reorderable

`Table.Reorderable` takes a pointer to the position's field. The table lists every record on one page, through `WithoutPagination`, since the user orders the whole list. Its default sort is the position column alone.

::include[../../../go/examples/shop/docs/tables/reordering/admin/categories.go#tables/reordering/1]{meta='title="admin/categories.go"'}

The list's toolbar shows **Reorder records**. It turns each row's leading cell into a handle, and sets the selection and the row links aside until **Finish reordering**. A pointer drags a row by its handle. From the keyboard, `Space` or `Enter` on a handle picks the row up, the arrow keys move it, `Space` or `Enter` drops it and `Escape` puts it back. A screen reader announces each step. A list that shows its records [as cards](layout.md#show-records-as-cards-on-a-phone) offers no **Reorder records**.

When a row drops, the list shows the order at once and sends every route key, in that order, to `POST /admin/categories/reorderings`. The first record takes position 1, the next 2, and so on. If the server refuses, the list returns to the order it had.

**Binds to:** a field of an integer type, signed or unsigned, or a pointer to one for a nullable column. A nullable column, such as the `order_column` that a package keeps for its own rows, holds no position until the first reorder fills one for every record. Until then, the database sorts its nulls first or last as its engine does. Any other type doesn't compile:

```text
string does not satisfy table.Position (string missing in ~int | ~int8 | ~int16 | ~int32 | ~int64 | ~uint | ~uint8 | ~uint16 | ~uint32 | ~uint64 | *int | *int8 | *int16 | *int32 | *int64 | *uint | *uint8 | *uint16 | *uint32 | *uint64)
```

## Decide who may reorder

Set the policy's `Reorder` to an ability that takes no record. Shop's `ReorderCategories` lets admins arrange the menu, and denies anyone else with the reason.

::include[../../../go/examples/shop/policies/policies.go#tables/reordering/2]{meta='title="policies/policies.go"'}

A reorderable table whose policy leaves `Reorder` out fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's categories resource: its table is reorderable, which its policy's Reorder decides who may do: set Reorder to the application's ability
```

A user whom the policy denies sees no **Reorder records**, and the server answers their request with `403`. A table that `ReadOnlyFor` makes [read-only](layout.md#make-a-table-read-only-for-some-users) for the user does the same.

## Count positions down

For a ranking read from the top down, set both the default sort and `ReorderDirection` to `table.SortDirectionDesc`. The first of the categories then takes the highest position, their count, and the last takes 1.

::include[../../../go/examples/shop/docs/tables/reordering/admin/categories.go#tables/reordering/3]{meta='title="admin/categories.go"'}

## What the panel checks at boot

The panel refuses to boot when a reorderable table can't show the whole order, and reports the first problem it finds. Each error follows `laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's categories resource: its table:`.

| Boot error | Fix |
|---|---|
| `a reorderable table shows every record on one page: add WithoutPagination or ClientSide` | List every record on one page, with [`WithoutPagination`](pagination.md#show-every-record-on-one-page) or a [browser table](client-side.md). |
| `a grouped table cannot be reordered: remove Groups or Reorderable` | Remove the table's groups. |
| `it keeps its order in the position column, so it lists its records by it: set DefaultSortBy(table.NewSort(&...position, table.SortDirectionAsc)) alone as its default sort` | Sort by the position column alone, in the reorder direction. |
| `its ReorderDirection orders nothing: add Reorderable to the table` | Add `Reorderable`, or remove the direction. |

Reorder related records in their own resource: a relation manager's reorderable table fails the boot with `its table is Reorderable, which orders every record of the related resource's scope`. A [lens](../../resources/lenses.md) can't reorder the records either, since it holds some of the resource's. A [table source](custom-data.md) and a [record store](../../resources/record-stores.md) refuse `Reorderable`, which writes the positions through a model's query.

## When the list's order is out of view

**Reorder records** is disabled while the list has a search, a filter, a tab or a sort of the user's, with the hint **Clear the search, filters and sort to reorder**. Each of them hides records or shows them in another order, and the server writes the position of every record.

The request names every record of the resource's scope once. The server refuses:

- no keys, a repeated key, or more keys than the table's `MaxSelectableRecords`, 1,000 by default, with `422` and an error on `keys`;
- a key that matches no record of the user's scope, with `404`;
- a list whose records changed since it loaded, because someone added or deleted one. Nothing is written, and the user sees **The list changed since it loaded. Reorder it again.** in a toast over the list's fresh rows.

## What the write guarantees

The server locks the listed records and writes their positions in one transaction, so two users who reorder at once can't interleave their positions. It writes only the positions that change, a null among them, and the update sets `updated_at` where the model has one.

Each position is written with an update query on the model, since a list's order isn't an edit of the record, so no model hook runs. Halogen dispatches [`RecordUpdated`](../reference/events.md#write-events) for each record whose position changed, with the position before and after. The activity log, the panel's broadcasts and your listeners see the change.

## Run code around the write

The resource's `BeforeReorder` and `AfterReorder` run in the same transaction. Each takes the context and the records in their new order, and reads the user from the context. `BeforeReorder` runs before any position is written, and `AfterReorder` once every position is written and dispatched. An error from either rolls the whole reorder back. Either one without `Reorderable` on the table fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's categories resource: it has a reorder hook, but its table isn't reorderable: make it Reorderable, or drop BeforeReorder and AfterReorder
```

Shop's categories pass `topLevelFirst` to `BeforeReorder`, which answers an order that puts a subcategory first with `403` and the reason. `announceFirst`, their `AfterReorder`, toasts the name of the category that opens the menu.

::include[../../../go/examples/shop/admin/category_menu.go#tables/reordering/4]{meta='title="admin/category_menu.go"'}

## Show the same order on the store

Order the store's own queries by the column, ascending as the resource's default sort, so the menu lists the categories as the team arranged them.

::include[../../../go/examples/shop/docs/tables/reordering/http/menu.go#tables/reordering/5]{meta='title="http/menu.go"'}

## Test reordering

`halogentest.Reorder(browser, "/admin/categories", "3", "1", "2")` posts those route keys in that order, as the list does when a row drops, for the user that the browser acts as. It returns the response to assert, such as `AssertForbidden` for a staff member. Shop's `admin/lists_test.go` checks both of the categories' hooks, and [Test tables](../testing/tables.md) sets the panel's tests up.

## See also

- How-to: [Sort a table](sort.md)
- How-to: [Search and sort loaded records in the browser](client-side.md)
- Reference: [Policy methods](../../users-and-access/policies.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test tables](../testing/tables.md)
