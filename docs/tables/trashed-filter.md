---
title: TrashedFilter
description: A table filter that brings a soft-deleting resource's trash into view, beside the other records or alone, to restore or delete for good.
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

`TrashedFilter` is a table filter that shows the records in a resource's trash, beside the others or alone. A resource that [soft-deletes](../resources/soft-deletes.md) its records moves what it deletes to the trash rather than out of the database, and its list leaves the trash out until this filter brings it back into view.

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

An admin deletes a product by mistake. Another admin picks "Only deleted records" under "Deleted products", finds it, and restores it. The orders that hold the product kept it all along, since the trash is a time in `deleted_at`, not a missing row.

The filter offers three choices in the panel's words:

| Choice | In the URL | Lists |
|---|---|---|
| "Without deleted records" | No value, or one that is neither of the others | The records outside the trash, as the list does until the user picks another choice |
| "With deleted records" | `filter[trashed]=1` or `true` | Every record, the trash included |
| "Only deleted records" | `filter[trashed]=0` or `false` | The trash alone |

Its chip reads as its choice does, as "Deleted products: Only deleted records".

**Binds to:** the trash of the table's resource, which `soft_deletes` names: a nullable `Option<Timestamp>` column such as `Product::deleted_at`. The filter has no column of its own.

**Fails at boot on a resource that deletes for good.** A resource without `soft_deletes` has no trash to show, and the panel refuses to boot with:

```text
ProductResource's `TrashedFilter` lists the trash, and the resource deletes its records for good: soft-delete them with `soft_deletes = Product::deleted_at`
```

## Options

`TrashedFilter::new()` takes no options of its own. It takes every [filter option](filter-basics.md) but `default`, since a list always opens without its trash:

| Method | Takes | Does |
|---|---|---|
| `label` | words or a catalog key | Names what the trash holds, "Trashed" by default |
| `name` | `&'static str` | The key it reads, `trashed` by default |
| `always_on` | | Keeps it on screen |

## Restoring and deleting for good

A record that the filter lists from the trash offers the built-in **Restore** and **Force delete** where the table's record actions include them, as above, and doesn't offer **Delete**. Each runs under its policy method, which a resource with `soft_deletes` must have:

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

Shop's `ProductPolicy` has both, for admins. [Delete, trash and restore records](../resources/soft-deletes.md) covers the delete's toast with its **Restore**, the bulk actions and what a force delete removes. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TrashedFilter.html)

## Testing

`query` sets the filter by its key, `filter[trashed]`, with `0` for the trash alone:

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

[Test resource pages and writes](../testing/resources.md) covers restoring and deleting for good in a test.

## See also

- How-to: [Delete, trash and restore records](../resources/soft-deletes.md)
- Reference: [Built-in actions](../actions/built-in-actions.md), Restore and Force delete among them
- Reference: [Filter basics](filter-basics.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
