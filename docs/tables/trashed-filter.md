---
title: TrashedFilter
description: Include or isolate soft-deleted records in a resource list.
type: reference
related:
  - resources/soft-deletes
  - tables/filter-basics
  - actions/built-in-actions
  - testing/resources
prerequisites:
  - tables/filters
filament: TrashedFilter
---

`TrashedFilter` controls whether a soft-deleting resource lists active records, deleted records or both.

## Usage

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::action::{
    ActionGroup, Actions, DeleteAction, ForceDeleteAction, RestoreAction,
};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn, TrashedFilter};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name,
    soft_deletes = Product::deleted_at
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required().max_length(255),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table
            .columns((TextColumn::new(Product::name).searchable(),))
            .filters((TrashedFilter::new().label("Deleted products"),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.group(
            ActionGroup::new()
                .add::<DeleteAction>()
                .add::<RestoreAction>()
                .add::<ForceDeleteAction>(),
        )
    }
}
# fn main() {}
```

An authorized user can locate a deleted product and restore it from the trash. [Delete, trash and restore records](../resources/soft-deletes.md) explains how `deleted_at` retains the record until force deletion.

The control offers these choices; its chip repeats the selected label:

| Choice | In the URL | Lists |
|---|---|---|
| "Without deleted records" | No value, or one that is neither of the others | The records outside the trash, as the list does until the user picks another choice |
| "With deleted records" | `filter[trashed]=1` or `true` | Every record, the trash included |
| "Only deleted records" | `filter[trashed]=0` or `false` | The trash alone |

**Binds to:** the resource's configured nullable timestamp column, such as `Product::deleted_at`. The filter itself takes no column.

A resource without `soft_deletes` fails the boot check:

```text
ProductResource's `TrashedFilter` lists the trash, and the resource deletes its records for good: soft-delete them with `soft_deletes = Product::deleted_at`
```

## Options

`TrashedFilter::new()` has no specialized options. It accepts shared [filter options](filter-basics.md) except `default`; lists start outside the trash.

## Restoring and deleting for good

Trashed rows can offer **Restore** and **Force delete** when declared as record actions. They do not offer **Delete**. A soft-deleting resource's policy must define `restore` and `force_delete`; Shop permits these to admins.

[Delete, trash and restore records](../resources/soft-deletes.md) covers action placement, bulk operations and restore toasts.

```rust,standalone_crate {title="src/models/product.rs"}
# use app::*;
use laravel::auth::{Access, policy};

use crate::models::{Product, User};

# pub struct ProductPolicy;
#[policy]
impl ProductPolicy {
    // view_any, create, update and delete, then the two abilities of the trash:

    pub fn restore(user: &User, _product: &Product) -> Access {
        match user.is_admin() {
            true => Access::allow(),
            false => Access::deny("Only an admin changes the catalog."),
        }
    }

    pub fn force_delete(user: &User, _product: &Product) -> Access {
        match user.is_admin() {
            true => Access::allow(),
            false => Access::deny("Only an admin changes the catalog."),
        }
    }
}
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TrashedFilter.html)

## Testing

Request `filter[trashed]=0` to list only deleted records. [Test resource pages and writes](../testing/resources.md) covers restore and force-delete assertions.

```rust,no_run,test_harness {title="tests/products.rs"}
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_trash_lists_the_deleted_products_alone(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let deleted =
        create!(Product::factory() { deleted_at: Some(laravel::now().timestamp()) })
            .await?;
    let kept = Product::factory().create().await?;

    app.halogen()
        .query([("filter[trashed]", "0")])
        .index::<ProductResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .assert_can_see_table_records([&deleted.slug])
        .assert_can_not_see_table_records([&kept.slug]);
    Ok(())
}
```

## See also

- How-to: [Delete, trash and restore records](../resources/soft-deletes.md)
- Reference: [Built-in actions](../actions/built-in-actions.md), Restore and Force delete among them
- Reference: [Filter basics](filter-basics.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
