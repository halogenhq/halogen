# Reordering

Let your team put records in order and save each one's position in a column.

## Introduction

Some lists have an order that only your team can decide, such as the categories in a store's menu. You may keep each category's position in an integer column and let your team move the rows. Pass the column to `reorderable`:

```rs title="src/admin/resources/categories.rs" preview="Three categories under a Reorder records button."
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, CategoryPolicy};

#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    record_title_attribute = Category::name
)]
impl halogen::ResourceHooks for CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components([TextInput::new(Category::name).required()])
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table
            .columns([TextColumn::new(Category::name)])
            .reorderable(Category::position)
    }
}
```

The table gets a **Reorder records** button. It adds a handle to each row, which your team can drag or move with the keyboard. The menu of each row has **Move up** and **Move down**, for everyone who can't drag. Halogen saves the order after each move and numbers the positions from 1.

A record that your team creates, copies or imports comes last in the list. To give it another place, set the position in your `mutate_before_create` [hook](../resources/lifecycle-hooks.md).

## Preparing the table

Moving one category changes the position of others, so the user needs to see the whole list. A reorderable table shows its records on [one page](sorting-and-pagination.md#showing-everything-on-one-page) and sorts them by the position. You may make it a [client-side table](custom-data.md#client-side) too.

The panel doesn't start if the table has another default sort, [groups](grouping.md) or [pages by cursor](sorting-and-pagination.md#keep-a-cursor-stable).

The button is disabled while the user searches, filters, opens a tab or sorts in another way.

A table that shows [cards](layout.md#showing-records-as-cards) or appears inside another page doesn't offer it. A phone shows cards too, so to reorder there, keep the rows using `without_stacked_on_mobile`.

One page holds up to 1,000 records. To allow a different number, change the table's [selection limit](sorting-and-pagination.md#limiting-bulk-selection).

## Choosing who may reorder

Since a move affects the whole list, the policy's answer can't depend on one record. Add a `reorder` method to the policy:

```rs title="src/models/category.rs"
use laravel::auth::{Access, policy};

use crate::models::{User, keeps_catalog};

pub struct CategoryPolicy;

#[policy]
impl CategoryPolicy {
    pub fn reorder(user: &User) -> Access {
        keeps_catalog(user)
    }
}
```

If the policy has no such method, your code doesn't compile. Users who fail the check see the list without the button.

A [read-only table](layout.md#making-a-table-read-only) doesn't offer reordering either.

## Counting down

By default, the first record has position 1. If the highest number should come first, change the direction using `reorder_direction`:

```rs title="src/admin/resources/categories.rs"
use halogen::table::{SortDirection, Table, TextColumn};

use crate::models::*;

fn table(table: Table<Category>) -> Table<Category> {
    table
        .columns([TextColumn::new(Category::name)])
        .reorderable(Category::position)
        .reorder_direction(SortDirection::Desc)
}
```

## Running code around a move

You may check an order before Halogen saves it using the `before_reorder` hook. The `after_reorder` hook runs once the positions are saved. Both receive the records in the order the user chose:

```rs title="src/admin/resources/categories.rs"
async fn before_reorder(
    categories: &[Category],
    _user: &User,
) -> laravel::Result<()> {
    match categories.first() {
        Some(first) if first.parent_id.is_some() => Err(laravel::abort_with(
            403,
            "The store's menu opens with a top-level category.",
        )),
        _ => Ok(()),
    }
}

async fn after_reorder(
    categories: &[Category],
    _user: &User,
) -> laravel::Result<()> {
    if let Some(first) = categories.first() {
        Notification::new(format!("{} opens the store's menu", first.name))
            .send()?;
    }
    Ok(())
}
```

The hooks and the save share one transaction. If a hook returns an error, every record keeps its old position.

Halogen only writes the positions that changed, and it doesn't run your model's own hooks for them. The [activity log](../resources/activity-log.md) gets one entry, for the record that the user moved.

### Handling changes from someone else

If someone added a category after the page loaded, Halogen saves nothing and asks the user to reorder the updated list. If someone deleted one, nothing is saved either, and the move fails with a `404`.

## Testing the order

You may reorder the list in a test. Pass the key of every record to `reorder`, in the order you want:

```rs title="tests/categories.rs"
use app::models::{Category, User};
use app::policies::AdminPolicy;
use halogen::Panel;
use halogen::testing::prelude::*;
use halogen_react::React;
use laravel::testing::prelude::*;
use tables::reordering::make_table_reorderable::CategoryResource;

/// Omit `app = with_ordered_menu` if the application's own panel has the list.
fn with_ordered_menu() -> Application {
    let panel = Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .resource::<CategoryResource>();
    app::testing::create_with(panel)
}

#[laravel::test(app = with_ordered_menu)]
async fn an_admin_moves_the_second_category_up(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let mut categories = Category::query()
        .order_by(Category::position.asc())
        .get()
        .await?;
    categories.swap(0, 1);

    app.halogen()
        .reorder::<CategoryResource>(categories.iter().map(|category| category.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    app.assert_database_has(
        "categories",
        json!({ "id": categories[0].id, "position": 1 }),
    )
    .await;
    Ok(())
}
```

## Using the order in your store

The position is an ordinary column. Sort by it wherever the store shows its categories. If your list counts down, sort in descending order here too:

```rs title="src/http/menu.rs"
use crate::models::Category;

async fn menu() -> laravel::Result<Vec<Category>> {
    Category::query()
        .order_by(Category::position.asc())
        .get()
        .await
}
```

## Available methods

The first two methods belong to the table. The hooks belong to the resource.

| Option | Method | Does |
|---|---|---|
| Position | `reorderable` | Save the order in an integer column. |
| Direction | `reorder_direction` | Count up from the first record or down to the last. |
| Hooks | `before_reorder`, `after_reorder` | Run code before or after the positions change. |
