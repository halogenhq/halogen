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

Let the shop's admins drag the categories into the order the store's menu shows them in, and keep that order in each category's `position` column.

Before you start, declare a resource and its typed table as described in [Tables, queries and filters](index.md), and give the model an integer column for the position. Shop's `Category` has `position: i32`.

## Make the table reorderable

Pass the position column to `Table::reorderable`. The table lists its records by that column, all on one page, since the user orders the whole list.

```rust,standalone_crate {title="src/admin/resources/categories.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{SortDirection, Table, TextColumn};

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
            .without_pagination()
            .default_sort(Category::position, SortDirection::Asc)
            .reorderable(Category::position)
    }
}
# fn main() {}
```

The list's toolbar shows **Reorder records**. It turns each row's leading cell into a handle and sets the selection and the row links aside; **Finish reordering** brings them back. A pointer drags a row by its handle. From the keyboard, Space or Enter on a handle picks the row up, the arrow keys move it, Space or Enter drops it and Escape puts it back, and a screen reader announces each step.

When a row drops, the list shows the order at once and sends the route key of every record, in that order, to `POST /admin/categories/reorderings`. The first record takes position 1, the next 2, and so on. If the server refuses, the list returns to the order it had.

**Binds to:** an `i16`, `i32` or `i64` column. Any other type fails to compile with “can't keep an order in a column of type `String`”.

## Decide who may reorder

Define the policy's `reorder` ability, which takes the user and no record. A reorderable resource whose policy lacks it fails to compile, and the compiler's help names `pub fn reorder(user: &User)`.

```rust,standalone_crate {title="src/models/category.rs"}
# use app::*;
use laravel::auth::{Access, policy};

use crate::models::{User, keeps_catalog};

pub struct CategoryPolicy;

#[policy]
impl CategoryPolicy {
    pub fn reorder(user: &User) -> Access {
        keeps_catalog(user)
    }
}
# fn main() {}
```

A user the policy denies sees no **Reorder records**, and the server answers their request with `403`. A table that is [read-only for the user](layout.md#make-a-table-read-only-for-some-users) does the same.

## Count positions down

Call `reorder_direction(SortDirection::Desc)` when the first record holds the highest position, as in a list read from the top of a ranking down. The default sort follows the direction.

```rust,standalone_crate
# use app::*;
use halogen::table::{SortDirection, Table, TextColumn};
use crate::models::*;

fn table(table: Table<Category>) -> Table<Category> {
    table
        .columns((TextColumn::new(Category::name),))
        .without_pagination()
        .default_sort(Category::position, SortDirection::Desc)
        .reorderable(Category::position)
        .reorder_direction(SortDirection::Desc)
}
# fn main() {}
```

The first of `count` records then takes position `count`, and the last takes 1.

## What the panel checks at boot

The panel refuses to boot when a reorderable table can't show the whole order in it:

| Boot error | Fix |
|---|---|
| ``CategoryResource puts every one of its records in order, which one page shows: add `without_pagination()` or `client_side()` to the table`` | List every record on one page, with [`without_pagination`](pagination.md) or a [client-side table](client-side.md). |
| ``CategoryResource can't group its records and keep them in the order of `position`: remove `groups(..)` or `reorderable(..)` `` | Remove the table's groups. |
| ``CategoryResource keeps its order in `position`, so it lists its records by it: set `default_sort(..::position, SortDirection::Asc)` alone as the table's default sort`` | Sort by the position column alone, in the reorder direction. |
| ``CategoryResource's `reorder_direction(..)` orders nothing: add `reorderable(..)` to the table`` | Add `reorderable`, or remove the direction. |

A relation manager's table can't be reorderable and fails to compile: reorder the related records in their own resource. Nor can a resource whose records come from a [custom data store](custom-data.md), since the positions are written through the model's query.

## When the list's order is out of view

**Reorder records** is disabled while the list has a search, a filter, a tab, a group or a sort of the user's, with the hint “Clear the search, filters and sort to reorder”. Each of them hides records or shows them in another order, and the server writes the position of every record.

The request names every record of the resource's scope once. The server refuses:

- a key that's missing or repeated, or more keys than the table's `max_selectable_records`, with `422` and an error on `keys`;
- a key that matches no record of the user's scope, with `404`;
- a list whose records changed since it loaded, because someone added or deleted one. Nothing is written, and the user sees “The list changed since it loaded. Reorder it again.”

## What the write guarantees

The server locks the listed records and writes their positions in one transaction, so two users who reorder at once can't interleave their positions. It writes only the positions that change.

Each position is written with an update query on the model, since a list's order isn't an edit of the record: the model's `updating` hook and model events don't run, and the query sets `updated_at`. Halogen dispatches its [`RecordUpdated` event](../reference/events.md) for each record whose position changed, with the position before and after, so the activity log, the panel's broadcasts and your listeners see the change.

## Run code around the write

Declare `before_reorder` and `after_reorder` in the resource to run code in the same transaction. Each takes the records in their order and the user; `after_reorder` sees the positions written. An error from either rolls the whole reorder back, and either one without `reorderable` in the table fails to compile.

```rust,standalone_crate {title="src/admin/resources/categories.rs"}
# use app::*;
# use halogen::form::{Form, TextInput};
# use halogen::table::{SortDirection, Table, TextColumn};
use halogen::Notification;

use crate::models::{Category, CategoryPolicy, User};

#[halogen::resource(model = Category, policy = CategoryPolicy)]
impl CategoryResource {
#     fn form(form: Form<Category>) -> Form<Category> {
#         form.components((TextInput::new(Category::name),))
#     }
#     fn table(table: Table<Category>) -> Table<Category> {
#         table
#             .columns((TextColumn::new(Category::name),))
#             .without_pagination()
#             .default_sort(Category::position, SortDirection::Asc)
#             .reorderable(Category::position)
#     }
    fn after_reorder(categories: &[Category], _user: &User) -> laravel::Result<()> {
        if let Some(first) = categories.first() {
            Notification::new(format!("{} opens the store's menu", first.name)).send()?;
        }
        Ok(())
    }
}
# fn main() {}
```

## Show the same order on the store

Order the store's own queries by the column, so the menu lists the categories as the team arranged them:

```rust,standalone_crate {title="src/http/menu.rs"}
# use app::*;
use crate::models::Category;

async fn menu() -> laravel::Result<Vec<Category>> {
    Category::query().order_by(Category::position.asc()).get().await
}
# fn main() {}
```

## Test reordering

The panel's test kit sends the request the list sends: `panel.reorder::<CategoryResource>([3, 1, 2])` posts those route keys in that order, as the user the test acts as. [Test tables](../testing/tables.md) sets the panel's tests up.

## See also

- How-to: [Sort a table](sort.md)
- How-to: [Search and sort loaded records in the browser](client-side.md)
- Reference: [Policy methods](../users-and-access/policies.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test tables](../testing/tables.md)
