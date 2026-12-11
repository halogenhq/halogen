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
  - tables
filament: TrashedFilter
---

`TrashedFilter` chooses active records, soft-deleted records or both.

## Usage

Add the control to a soft-deleting product resource so authorized users can find records to restore.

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

```text
ProductResource's `TrashedFilter` lists the trash, and the resource deletes its records for good: soft-delete them with `soft_deletes = Product::deleted_at`
```

**Binds to:** The resource’s configured nullable deletion timestamp. The constructor takes no column; boot rejects a resource without soft deletes.

**Compiles only on:** a table of its declared model. The deletion-column configuration is checked at boot.

## Options

`TrashedFilter::new()` adds no specialized settings. It accepts [shared filter options](filter-basics.md) except defaults. Lists begin outside the trash.

| Choice | URL value | Result |
|---|---|---|
| Without deleted records | absent or unrecognized | Active records. |
| With deleted records | `1` or `true` | Active and deleted records. |
| Only deleted records | `0` or `false` | Deleted records. |

## Restoring and deleting for good

Declare Restore and Force delete actions for deleted rows. Their policies are `restore` and `force_delete`; ordinary Delete is absent on a trashed row. [Delete, trash and restore records](../resources/soft-deletes.md) covers the transaction and bulk workflows.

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

## Testing

Request `filter[trashed]=0` to isolate deleted records. Verify Restore and Force delete separately under their policies. [Test resource pages and writes](../testing/resources.md) covers those write helpers.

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

- How-to: [Lay out filters](filter-layout.md)
- Reference: [Filter basics](filter-basics.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
