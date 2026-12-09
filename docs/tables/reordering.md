---
title: Let users reorder records
description: Let users drag a list's rows into the order a column keeps, as the shop's categories set the order of the store's menu, under a policy ability of their own.
type: how-to
related:
  - tables/sort
  - tables/editable-cells
  - resources/simple-resources
  - users-and-access/policies
prerequisites:
  - core-concepts/authorization
filament: reorderable
roadmap: [P26]
---

Let an admin drag the shop's categories into the order the store's menu shows them, and keep that order in the categories' `position` column.

Before you start: a model with an integer column that holds the order, as `Category::position` (`#[default]`, `0` for a new category), and its resource, as in [Create a resource](../resources/create-a-resource.md).

## Make the table reorderable

`reorderable` names the column that holds the order:

```rust,ignore {title="src/admin/resources/categories.rs"}
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, CategoryPolicy};

#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    record_title_attribute = Category::name
)]
impl CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((TextInput::new(Category::name).required(),))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table
            .columns((TextColumn::new(Category::name),))
            .reorderable(Category::position)
    }
}
```

Each row gets a handle to drag it by, and the handle works from the keyboard too, so a user who doesn't use a pointer moves a row up and down the list as well. When the user drops a row, the panel sends the records' keys in their new order, as `POST /admin/categories/reorderings` with `{ "keys": [..] }`, and the server writes each record's `position` in that order.

## Decide who may reorder

Reordering is a write of its own, authorized by the policy's `reorder` method, which takes the user and no record:

```rust,ignore {title="src/models/category.rs"}
#[policy]
impl CategoryPolicy {
    pub fn reorder(user: &User) -> Access {
        keeps_catalog(user)
    }
}
```

A table that calls `reorderable` on a resource whose policy has no `reorder` method doesn't compile. A user whom `reorder` denies sees no handles, and a reordering they send anyway gets a `403`. Here only an admin reorders the catalog, and a member of the staff reads the list in its order.

## What the write guarantees

- The server writes every position in one database transaction, so a failure halfway leaves the order as it was.
- A [read-only table](layout.md#make-a-table-read-only-for-some-users) offers no handles, and refuses a reordering sent by hand with a `403`.

## Show the records in their order

Reordering sets the column; the list still sorts as its sort says. Sort the list by the same column by default, so the rows show in the order the user set:

```rust,ignore
table
    .reorderable(Category::position)
    .default_sort(Category::position, SortDirection::Asc)
```

The store's own pages read the categories in the same order, by `position`.

## See also

- Guide: [Sort a table](sort.md)
- Guide: [Manage records in modals](../resources/simple-resources.md)
- Reference: [Policy methods](../users-and-access/policies.md)
- Concept: [The life of a write](../core-concepts/writes.md)
