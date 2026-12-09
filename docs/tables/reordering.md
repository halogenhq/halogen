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
  - core-concepts/authorization
filament: reorderable
roadmap: [P26]
---

Let catalog admins arrange categories by dragging rows, and store that order in `Category::position`.

Before you start: [Create a resource](../resources/create-a-resource.md) over a model with an integer position column. Shop's `Category::position` defaults to `0`.

## Make the table reorderable

Pass the position column to `reorderable`:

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

Rows display drag handles with keyboard controls. Dropping a row sends `POST /admin/categories/reorderings` with `{ "keys": [..] }`; the server assigns positions in the submitted order.

## Decide who may reorder

Declare the policy's `reorder` ability with a user argument and no record:

```rust,ignore {title="src/models/category.rs"}
#[policy]
impl CategoryPolicy {
    pub fn reorder(user: &User) -> Access {
        keeps_catalog(user)
    }
}
```

A reorderable resource without this policy method fails to compile. Denied users see no handles, and direct requests return `403`. In this example, staff can read categories while admins arrange them.

## What the write guarantees

Positions are written in one database transaction. A failure rolls back the entire reorder. A [read-only table](layout.md#make-a-table-read-only-for-some-users) hides handles and rejects reorder requests with `403`.

## Show the records in their order

Set the default sort to the position column so the list displays the stored order:

```rust,ignore
table
    .reorderable(Category::position)
    .default_sort(Category::position, SortDirection::Asc)
```

Use that order when querying categories for the store's menu too.

## See also

- Guide: [Sort a table](sort.md)
- Guide: [Manage records in modals](../resources/simple-resources.md)
- Reference: [Policy methods](../users-and-access/policies.md)
- Concept: [The life of a write](../core-concepts/writes.md)
