---
title: Reordering
description: Let your team drag records into order and save each one's position in a column.
type: how-to
related:
  - tables/sorting-and-pagination
  - tables/layout
  - tables/custom-data
  - resources/lifecycle-hooks
---

## Introduction

Some lists have an order that only your team can decide, such as the categories in a store's menu. You may keep each category's position in an integer column and let your team drag the rows. Pass the column to :rust[`reorderable`]:go[`Reorderable`]:

::include[../../rust/examples/shop/docs/tables/src/reordering.rs#tables/reordering/1]{meta='title="src/admin/resources/categories.rs" preview="Three categories under a Reorder records button."'}

::include[../../go/examples/shop/docs/tables/reordering/admin/categories.go#tables/reordering/1]{meta='title="admin/categories.go"'}

The table has a **Reorder records** button. It adds a handle to each row, which your team can drag or move with the keyboard. Halogen saves the order after each move and numbers the positions from 1.

## Preparing the table

Moving one category changes the position of others, so the user needs to see the whole list. Halogen checks these rules when the panel starts:

- The table shows its records on [one page](sorting-and-pagination.md). A [client-side table](custom-data.md#client-side) does this too.
- The position column is the only default sort.
- The table has no [groups](grouping.md).

The button is disabled while the user searches, filters, opens a tab or sorts in another way. A table that shows [cards](layout.md) or appears inside another page doesn't offer it.

A phone shows cards too. To reorder there, keep the rows using :rust[`without_stacked_on_mobile`]:go[`WithoutStackedOnMobile`].

One page holds up to 1,000 records. To allow a different number, change the table's [selection limit](../actions/bulk-actions.md).

## Choosing who may reorder

Since a move affects the whole list, the policy decides without looking at a record. Add a :rust[`reorder` method to the policy]:go[`Reorder` ability to the policy]:

::include[../../rust/examples/shop/docs/tables/src/reordering.rs#tables/reordering/2]{meta='title="src/models/category.rs"'}

::include[../../go/examples/shop/policies/policies.go#tables/reordering/2]{meta='title="policies/policies.go"'}

:::rust
If the policy has no such method, your code doesn't compile. Users who fail the check see the list without the button.
:::

:::go
If the policy has no such ability, the panel doesn't start. Users who fail the check see the list without the button.
:::

A [read-only table](layout.md) doesn't offer reordering either.

## Counting down

By default, the first record has position 1. If the highest number should come first, change the direction using :rust[`reorder_direction`]:go[`ReorderDirection`]. The default sort must use the same direction:

::include[../../rust/examples/shop/docs/tables/src/reordering.rs#tables/reordering/3]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/tables/reordering/admin/categories.go#tables/reordering/3]{meta='title="admin/categories.go"'}

## Running code around a move

You may check an order before Halogen saves it using the :rust[`before_reorder`]:go[`BeforeReorder`] hook. The :rust[`after_reorder`]:go[`AfterReorder`] hook runs once the positions are saved. Both receive the records in the order the user chose:

::include[../../rust/examples/shop/docs/tables/src/reordering.rs#tables/reordering/4]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/admin/category_menu.go#tables/reordering/4]{meta='title="admin/category_menu.go"'}

:::go
Register both hooks on the resource with `BeforeReorder(topLevelFirst)` and `AfterReorder(announceFirst)`.
:::

The hooks and the save share one transaction. If a hook returns an error, every record keeps its old position.

Halogen writes only the positions that changed. It doesn't run your model's own hooks for them.

### Handling changes from someone else

Each move sends the whole list in its order. Halogen compares it with the records that the resource shows at that time.

If someone added a category after the page loaded, Halogen saves nothing and asks the user to reorder the updated list. If someone deleted one, the move fails with a `404` and nothing is saved.

## Testing the order

You may reorder the list from a test. Pass the key of every record to :rust[`reorder`]:go[`halogentest.Reorder`], in the order you want:

::include[../../rust/examples/shop/docs/tables/tests/samples/reordering.rs#tables/reordering/test]{meta='title="tests/categories.rs"'}

::include[../../go/examples/shop/docs/tables/reordering/tests/categories_test.go#tables/reordering/test]{meta='title="tests/categories_test.go"'}

## Using the order in your store

The position is an ordinary column. Sort by it wherever the store shows its categories. If your list counts down, sort in descending order here too:

::include[../../rust/examples/shop/docs/tables/src/reordering.rs#tables/reordering/5]{meta='title="src/http/menu.rs"'}

::include[../../go/examples/shop/docs/tables/reordering/http/menu.go#tables/reordering/5]{meta='title="http/menu.go"'}

## Available methods

The first two methods belong to the table. The hooks belong to the resource.

| Option | Rust | Go | Does |
|---|---|---|---|
| Position | `reorderable` | `Reorderable` | Save the order in an integer column. |
| Direction | `reorder_direction` | `ReorderDirection` | Count up from the first record or down to the last. |
| Hooks | `before_reorder`, `after_reorder` | `BeforeReorder`, `AfterReorder` | Run code before or after the positions change. |
