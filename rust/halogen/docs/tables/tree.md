# Tree

Show each record under its parent, and let your team put records in order and move them from one parent to another.

## Introduction

Sometimes the records of a table belong under one another, such as Headphones under Audio in a store's menu. You may show them as a tree. Pass the column that holds the parent's key to the `tree` method:

```rs title="src/admin/resources/categories.rs" preview="Audio with Headphones and Speakers under it, Kitchen with Coffee and Cookware under it, and Workspace."
use halogen::form::{Form, Select, TextInput};
use halogen::table::{SortDirection, Table, TextColumn};

use crate::models::{Category, CategoryPolicy};

#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    record_title_attribute = Category::name
)]
impl halogen::ResourceHooks for CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required(),
            Select::tree(Category::parent_id, Category::name, Category::parent_id)
                .label("Parent")
                .ignore_record(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table
            .columns([TextColumn::new(Category::name)])
            .without_pagination()
            .default_sort(Category::position, SortDirection::Asc)
            .tree(Category::parent_id)
    }
}
```

Each category stands under its parent, in the table's default sort. Every branch starts open. The arrow beside a parent closes its branch, and so does the left arrow key.

If someone searches, filters or sorts in another way, the table lists the matching records in plain rows. The tree comes back once they clear it.

## Preparing the table

A tree needs every record at once. When the panel starts, Halogen checks that the table:

- shows its records on [one page](sorting-and-pagination.md#showing-everything-on-one-page), as a [client-side table](custom-data.md#client-side) also does
- has no [tabs](tabs-and-saved-views.md), [groups](grouping.md), [cards](layout.md#showing-records-as-cards) or [rows that expand](layout.md#expanding-a-row)
- is the resource's own table, and not the one of a [lens](../resources/lenses.md) or a [relation manager](../resources/managing-relationships.md)

A tree holds up to 1,000 records. A longer list shows plain rows on pages, and nobody can reorder it, so leave a list of that size flat or [filter](filters.md) it.

## Reordering the tree

You may let your team move the records. Keep each record's position in an integer column and pass it to `reorderable`:

```rs title="src/admin/resources/categories.rs" preview="The tree of categories with a handle beside each row, under a Finish reordering button."
fn table(table: Table<Category>) -> Table<Category> {
    table
        .columns([TextColumn::new(Category::name)])
        .without_pagination()
        .default_sort(Category::position, SortDirection::Asc)
        .tree(Category::parent_id)
        .reorderable(Category::position)
}
```

The table gets a **Reorder records** button, which adds a handle to each row. Your team drags a row up or down to change its place, and to the right or left to change its level. What is under the row moves with it. A phone shows the tree in rows too, so your team can reorder it there.

The menu of each row does the same without a drag. **Move up** and **Move down** change its place among the records beside it. **Move under** puts it under the record before it, and **Move out of** takes it out of its parent.

From the keyboard, Space picks a row up and drops it. The up and down arrows change its place, the left and right arrows change its level, and Escape puts it back.

A move to another parent is an edit of the record, so it goes through the form. The form needs a [tree select](../forms/relationship-select.md#tree-selects) of the parent that [leaves out the record itself](../forms/relationship-select.md#leaving-out-the-record-being-edited), as in the first example. If it's missing, the panel doesn't start.

Halogen numbers the positions from 1 under each parent. A list that sorts by the position alone, such as an export or the API, mixes the branches.

### Choosing who may move a record

The policy needs the same `reorder` method as [any reorderable table](reordering.md#choosing-who-may-reorder). To move a record to another parent, the user must also be allowed to update that record. The row's menu only offers **Move under** and **Move out of** to users who may.

If a user may not see the parent's field, the table lists the records in plain rows for them.

### Limiting the levels

By default, a tree may have any number of levels. If your store's menu only has two, you may say so using the `max_depth` method:

```rs title="src/admin/resources/categories.rs"
use halogen::table::{SortDirection, Table, TextColumn};

use crate::models::Category;

fn table(table: Table<Category>) -> Table<Category> {
    table
        .columns([TextColumn::new(Category::name)])
        .without_pagination()
        .default_sort(Category::position, SortDirection::Asc)
        .tree(Category::parent_id)
        .max_depth(2)
        .reorderable(Category::position)
}
```

The records without a parent are the first level. The limit applies to a move in the table and to the tree select in the form. It doesn't check a record that your own code saves, and records that are already deeper still show.

## Running code around a move

A move runs `before_reorder` and `after_reorder`, as in [any reorderable table](reordering.md#running-code-around-a-move). They receive the records under the new parent, in their new order.

If the parent changes, the [hooks of a save](../resources/lifecycle-hooks.md) run first, in the same transaction. A move checks the rules of the parent's field alone. If another field depends on the parent, such as a name that must be unique under it, check it in the database or in the `before_save` hook.

### Handling changes from someone else

If someone else moved, added or deleted a record so that the place is gone, Halogen saves nothing and asks the user to reorder the updated list. If the record itself changed, the user is asked to reload it. A move never puts a record under itself or under what it holds.

## Testing a move

You may move a record in a test. Pass its key, the key of its new parent and the key of the record that it goes before to `move_record`:

```rs title="tests/categories.rs"
use app::models::{Category, User};
use app::policies::AdminPolicy;
use halogen::Panel;
use halogen::testing::prelude::*;
use halogen_react::React;
use laravel::testing::prelude::*;
use tables::tree::move_records::CategoryResource;

/// Omit `app = with_category_tree` if the application's own panel has the list.
fn with_category_tree() -> Application {
    let panel = Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .resource::<CategoryResource>();
    app::testing::create_with(panel)
}

#[laravel::test(app = with_category_tree)]
async fn an_admin_moves_coffee_before_headphones(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let named = async |name: &'static str| {
        Category::query()
            .filter(Category::name.eq(name))
            .first_or_fail()
            .await
    };
    let (audio, headphones, coffee) = (
        named("Audio").await?,
        named("Headphones").await?,
        named("Coffee").await?,
    );

    app.halogen()
        .move_record::<CategoryResource>(
            coffee.id,
            Some(&audio.id.to_string()),
            Some(&headphones.id.to_string()),
        )
        .acting_as(&admin)
        .await
        .assert_redirect();

    app.assert_database_has(
        "categories",
        json!({ "id": coffee.id, "parent_id": audio.id, "position": 1 }),
    )
    .await;
    Ok(())
}
```

Pass `None` as the parent for the first level, and as the last argument for the last place.

## Available methods

These methods belong to the table. The hooks and the direction of the order are on [Reordering](reordering.md#available-methods).

| Option | Method | Does |
|---|---|---|
| Tree | `tree` | Show each record under its parent. |
| Levels | `max_depth` | Limit how deep a move may put a record. |
| Position | `reorderable` | Save the order in an integer column. |
