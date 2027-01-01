---
title: Reordering
description: Let your team put records in order and save each one's position in a column.
---

## Introduction

Some lists have an order that only your team can decide, such as the categories in a store's menu. You may keep each category's position in an integer column and let your team move the rows. Pass the column to :rust[`reorderable`]:go[`Reorderable`]:php[`reorderable`]:

::include[../../rust/examples/shop/docs/tables/src/reordering.rs#tables/reordering/1]{meta='title="src/admin/resources/categories.rs" preview="Three categories under a Reorder records button."'}

::include[../../go/examples/shop/docs/tables/reordering/admin/categories.go#tables/reordering/1]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/app/Tables/Reordering/CategoryResource.php#tables/reordering/1]{meta='title="app/Admin/CategoryResource.php"'}

The table gets a **Reorder records** button. It adds a handle to each row, which your team can drag or move with the keyboard. The menu of each row has **Move up** and **Move down**, for everyone who can't drag. Halogen saves the order after each move and numbers the positions from 1.

A record that your team creates, copies or imports comes last in the list. To give it another place, set the position in your :rust[`mutate_before_create`]:go[`MutateBeforeCreate`]:php[`mutateBeforeCreate`] [hook](../resources/lifecycle-hooks.md).

## Preparing the table

Moving one category changes the position of others, so the user needs to see the whole list. A reorderable table shows its records on [one page](sorting-and-pagination.md#showing-everything-on-one-page) and sorts them by the position. You may make it a [client-side table](custom-data.md#client-side) too.

The panel doesn't start if the table has another default sort, [groups](grouping.md) or [pages by cursor](sorting-and-pagination.md#keep-a-cursor-stable).

The button is disabled while the user searches, filters, opens a tab or sorts in another way.

A table that shows [cards](layout.md#showing-records-as-cards) or appears inside another page doesn't offer it. A phone shows cards too, so to reorder there, keep the rows using :rust[`without_stacked_on_mobile`]:go[`WithoutStackedOnMobile`]:php[`withoutStackedOnMobile`].

One page holds up to 1,000 records. To allow a different number, change the table's [selection limit](sorting-and-pagination.md#limiting-bulk-selection).

## Choosing who may reorder

Since a move affects the whole list, the policy's answer can't depend on one record. Add a :rust[`reorder` method to the policy]:go[`Reorder` ability to the policy]:php[`reorder` method to the policy]:

::include[../../rust/examples/shop/docs/tables/src/reordering.rs#tables/reordering/2]{meta='title="src/models/category.rs"'}

::include[../../go/examples/shop/policies/policies.go#tables/reordering/2]{meta='title="policies/policies.go"'}

::include[../../php/examples/shop/app/Policies/CategoryPolicy.php#tables/reordering/2]{meta='title="app/Policies/CategoryPolicy.php"'}

:::rust
If the policy has no such method, your code doesn't compile. Users who fail the check see the list without the button.
:::

:::go
If the policy has no such ability, the panel doesn't start. Users who fail the check see the list without the button.
:::

:::php
If the policy has no such method, the panel doesn't start. Users who fail the check see the list without the button.
:::

A [read-only table](layout.md#making-a-table-read-only) doesn't offer reordering either.

## Counting down

By default, the first record has position 1. If the highest number should come first, :rust[change the direction using `reorder_direction`]:go[change the direction using `ReorderDirection`]:php[sort the table in descending order]:

::include[../../rust/examples/shop/docs/tables/src/reordering.rs#tables/reordering/3]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/tables/reordering/admin/categories.go#tables/reordering/3]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/tables/reordering.php#tables/reordering/3]{meta='title="app/Admin/CategoryResource.php"'}

## Running code around a move

You may check an order before Halogen saves it using the :rust[`before_reorder`]:go[`BeforeReorder`]:php[`beforeReorder`] hook. The :rust[`after_reorder`]:go[`AfterReorder`]:php[`afterReorder`] hook runs once the positions are saved. Both receive the records in the order the user chose:

::include[../../rust/examples/shop/docs/tables/src/reordering.rs#tables/reordering/4]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/admin/category_menu.go#tables/reordering/4]{meta='title="admin/category_menu.go"'}

::include[../../php/examples/shop/docs/app/Tables/Reordering/HookedCategoryResource.php#tables/reordering/4]{meta='title="app/Admin/CategoryResource.php"'}

:::go
Register both hooks on the resource with `BeforeReorder(topLevelFirst)` and `AfterReorder(announceFirst)`.
:::

The hooks and the save share one transaction. If a hook :rust[returns an error]:go[returns an error]:php[throws an exception], every record keeps its old position.

Halogen only writes the positions that changed, and it doesn't run your model's own hooks for them. The [activity log](../resources/activity-log.md) gets one entry, for the record that the user moved.

### Handling changes from someone else

If someone added a category after the page loaded, Halogen saves nothing and asks the user to reorder the updated list. If someone deleted one, nothing is saved either, and the move fails with a `404`.

## Testing the order

You may reorder the list in a test. Pass the key of every record to :rust[`reorder`]:go[`halogentest.Reorder`]:php[`reorder`], in the order you want:

::include[../../rust/examples/shop/docs/tables/tests/samples/reordering.rs#tables/reordering/test]{meta='title="tests/categories.rs"'}

::include[../../go/examples/shop/docs/tables/reordering/tests/categories_test.go#tables/reordering/test]{meta='title="tests/categories_test.go"'}

::include[../../php/examples/shop/tests/Samples/ReorderCategoriesTest.php#tables/reordering/test]{meta='title="tests/Feature/ReorderCategoriesTest.php"'}

## Using the order in your store

The position is an ordinary column. Sort by it wherever the store shows its categories. If your list counts down, sort in descending order here too:

::include[../../rust/examples/shop/docs/tables/src/reordering.rs#tables/reordering/5]{meta='title="src/http/menu.rs"'}

::include[../../go/examples/shop/docs/tables/reordering/http/menu.go#tables/reordering/5]{meta='title="http/menu.go"'}

::include[../../php/examples/shop/docs/app/Tables/Reordering/Menu.php#tables/reordering/5]{meta='title="app/Menu.php"'}

## Available methods

The first two methods belong to the table. The hooks belong to the resource.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Position | `reorderable` | `Reorderable` | `reorderable` | Save the order in an integer column. |
| Direction | `reorder_direction` | `ReorderDirection` | `defaultSort` | Count up from the first record or down to the last. |
| Hooks | `before_reorder`, `after_reorder` | `BeforeReorder`, `AfterReorder` | `beforeReorder`, `afterReorder` | Run code before or after the positions change. |
