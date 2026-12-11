---
title: Let users reorder records
description: Let authorized users reorder records with drag handles and persist their positions in an integer column.
type: how-to
related:
  - tables/sort
  - tables/editable-cells
  - resources/simple-resources
  - users-and-access/policies
prerequisites:
  - concepts/authorization
filament: reorderable
roadmap: [P26]
---

Let authorized catalog staff arrange categories and persist that order in an integer position column.

Before you start, declare a resource and its typed table as described in [Tables, queries and filters](index.md).

## Make the table reorderable

Pass the typed position column to `reorderable`. Drag handles and keyboard controls let users submit an order. The request is `POST /admin/categories/reorderings` with a `keys` array, and the server assigns positions in that sequence.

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

## Decide who may reorder

Define the policy’s record-free `reorder` ability. A reorderable resource without it fails to compile. Users it denies receive no handles; direct requests return `403`.

```rust,ignore {title="src/models/category.rs"}
#[policy]
impl CategoryPolicy {
    pub fn reorder(user: &User) -> Access {
        keeps_catalog(user)
    }
}
```

## What the write guarantees

All submitted positions are written in a single transaction. A failure rolls back the reorder. Read-only tables also hide the controls and reject requests with `403`.

## Show the records in their order

Set the table’s default sort to the position column. Use the same stored order in storefront queries so menu order agrees with the panel.

```rust,ignore
table
    .reorderable(Category::position)
    .default_sort(Category::position, SortDirection::Asc)
```

## See also

- How-to: [Sort a table](sort.md)
- Reference: [Policy methods](../users-and-access/policies.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test tables](../testing/tables.md)
