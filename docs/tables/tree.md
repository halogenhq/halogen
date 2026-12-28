---
title: Tree
description: Show each record under its parent, and let your team put records in order and move them from one parent to another.
type: how-to
related:
  - tables/reordering
  - tables/grouping
  - forms/relationship-select
  - resources/lifecycle-hooks
---

## Introduction

Sometimes the records of a table belong under one another, such as Headphones under Audio in a store's menu. You may show them as a tree. :rust[Pass the column that holds the parent's key to the `tree` method:]:go[Pass the relationship to the parent to the `Tree` method:]:php[Pass the relationship to the parent to the `tree` method:]

::include[../../rust/examples/shop/docs/tables/src/tree.rs#tables/tree/1]{meta='title="src/admin/resources/categories.rs" preview="Audio with Headphones and Speakers under it, Kitchen with Coffee and Cookware under it, and Workspace."'}

::include[../../go/examples/shop/docs/tables/tree/admin/categories.go#tables/tree/1]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/app/Tables/Tree/CategoryResource.php#tables/tree/1]{meta='title="app/Admin/CategoryResource.php"'}

Each category stands under its parent, in the table's default sort. Every branch starts open. The arrow beside a parent closes its branch, and so does the left arrow key.

If someone searches, filters or sorts in another way, the table lists the matching records in plain rows. The tree comes back once they clear it.

## Preparing the table

A tree shows every record at once, on [one page](sorting-and-pagination.md#showing-everything-on-one-page). When the panel starts, Halogen checks that the table:

- has no [pages by cursor](sorting-and-pagination.md#keep-a-cursor-stable)
- has no [tabs](tabs-and-saved-views.md), [groups](grouping.md), [cards](layout.md#showing-records-as-cards) or [rows that expand](layout.md#expanding-a-row)
- is the resource's own table, and not the one of a [lens](../resources/lenses.md) or a [relation manager](../resources/managing-relationships.md)

A tree holds up to 1,000 records. A longer list shows plain rows on pages, and nobody can reorder it, so leave a list of that size flat or [filter](filters.md) it.

## Reordering the tree

You may let your team move the records. Keep each record's position in an integer column and pass it to :rust[`reorderable`]:go[`Reorderable`]:php[`reorderable`], which also makes it the table's default sort:

::include[../../rust/examples/shop/docs/tables/src/tree.rs#tables/tree/reorder]{meta='title="src/admin/resources/categories.rs" preview="The tree of categories with a handle beside each row, under a Finish reordering button."'}

::include[../../go/examples/shop/docs/tables/tree/admin/categories.go#tables/tree/reorder]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/app/Tables/Tree/MenuCategoryResource.php#tables/tree/reorder]{meta='title="app/Admin/CategoryResource.php"'}

The table gets a **Reorder records** button, which adds a handle to each row. Your team drags a row up or down to change its place, and to the right or left to change its level. What is under the row moves with it. A phone shows the tree in rows too, so your team can reorder it there.

The menu of each row does the same without a drag. **Move up** and **Move down** change its place among the records beside it. **Move under** puts it under the record before it, and **Move out of** takes it out of its parent.

From the keyboard, Space picks a row up and drops it. The up and down arrows change its place, the left and right arrows change its level, and Escape puts it back.

A move to another parent is an edit of the record, so it goes through the form. The form needs a [tree select](../forms/relationship-select.md#tree-selects) of the parent that [leaves out the record itself](../forms/relationship-select.md#leaving-out-the-record-being-edited), as in the first example. If it's missing, the panel doesn't start.

Halogen numbers the positions from 1 under each parent. A list that sorts by the position alone, such as an export or the API, mixes the branches.

### Choosing who may move a record

The policy needs the same :rust[`reorder` method]:go[`Reorder` ability]:php[`reorder` method] as [any reorderable table](reordering.md#choosing-who-may-reorder). To move a record to another parent, the user must also be allowed to update that record. The row's menu only offers **Move under** and **Move out of** to users who may.

If a user may not see the parent's field, the table lists the records in plain rows for them.

### Limiting the levels

By default, a tree may have any number of levels. If your store's menu only has two, you may say so using the :rust[`max_depth`]:go[`MaxDepth`]:php[`maxDepth`] method:

::include[../../rust/examples/shop/docs/tables/src/tree.rs#tables/tree/max-depth]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/tables/tree/admin/categories.go#tables/tree/max-depth]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/tables/tree.php#tables/tree/max-depth]{meta='title="app/Admin/CategoryResource.php"'}

The records without a parent are the first level. The limit applies to a move in the table and to the tree select in the form. It doesn't check a record that your own code saves, and records that are already deeper still show.

## Running code around a move

A move runs :rust[`before_reorder` and `after_reorder`]:go[`BeforeReorder` and `AfterReorder`]:php[`beforeReorder` and `afterReorder`], as in [any reorderable table](reordering.md#running-code-around-a-move). They receive the records under the new parent, in their new order.

If the parent changes, the [hooks of a save](../resources/lifecycle-hooks.md) run first, in the same transaction. A move checks the rules of the parent's field alone. If another field depends on the parent, such as a name that must be unique under it, check it in the database or in the :rust[`before_save`]:go[`BeforeSave`]:php[`beforeSave`] hook.

### Handling changes from someone else

If someone else moved, added or deleted a record so that the place is gone, Halogen saves nothing and asks the user to reorder the updated list. If the record itself changed, the user is asked to reload it. A move never puts a record under itself or under what it holds.

## Testing a move

You may move a record in a test. Pass its key, the key of its new parent and the key of the record that it goes before to :rust[`move_record`]:go[`halogentest.Move`]:php[`move`]:

::include[../../rust/examples/shop/docs/tables/tests/samples/tree.rs#tables/tree/test]{meta='title="tests/categories.rs"'}

::include[../../go/examples/shop/docs/tables/tree/tests/categories_test.go#tables/tree/test]{meta='title="tests/categories_test.go"'}

::include[../../php/examples/shop/tests/Samples/MoveCategoriesTest.php#tables/tree/test]{meta='title="tests/Feature/MoveCategoriesTest.php"'}

:::rust
Pass `None` as the parent for the first level, and as the last argument for the last place.
:::

:::go
Pass `nil` as the parent for the first level, and as the last argument for the last place.
:::

:::php
Leave out `under` for the first level, and `before` for the last place.
:::

## Available methods

These methods belong to the table. The hooks and the direction of the order are on [Reordering](reordering.md#available-methods).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Tree | `tree` | `Tree` | `tree` | Show each record under its parent. |
| Levels | `max_depth` | `MaxDepth` | `maxDepth` | Limit how deep a move may put a record. |
| Position | `reorderable` | `Reorderable` | `reorderable` | Save the order in an integer column. |
