---
title: Quickstart
description: Build a products resource with a searchable list, validated form, policy, smoke test and schema snapshot in about 15 minutes.
type: tutorial
related:
  - getting-started/installation
  - tutorial/index
  - resources/create-a-resource
  - testing/smoke-tests
prerequisites:
  - getting-started/installation
---

Build a products resource with a searchable list, a form and a deletion rule. After about 15 minutes, you can create products in the browser and run a smoke test and schema snapshot.

![Shop's product form with details, pricing, inventory and category fields](../../art/product-light.webp)

## Before you start

Complete [Installation](installation.md): the panel is registered, you can log in at `/admin`, and `laravel dev` is running.

## The products have a table

Generate a migration, then replace its contents with the table below:

```shell
laravel make:migration create_products_table
```

```rust,standalone_crate {title="database/migrations/2026_12_10_090000_create_products_table.rs"}
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("products", |table| {
            table.id();
            table.string("name");
            table.string("sku").length(32).unique();
            table.decimal("price", 10, 2);
            table.integer("stock").default(0);
            table.timestamps();
        })
        .await
}
# fn main() {}
```

Apply it:

```shell
laravel migrate
```

The command lists the applied migration. The database has a `products` table with a unique SKU and stock that defaults to zero.

## A product is a model with a policy

Create the model, its policy and its factory in one file:

```rust,standalone_crate {title="src/models/product.rs"}
# use app::*;
use laravel::auth::{Access, policy};
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::User;

/// Something the shop sells.
#[model]
pub struct Product {
    pub id: i64,
    pub name: String,
    /// The stock-keeping unit that the warehouse labels the product with.
    pub sku: String,
    pub price: Decimal,
    /// The units on the shelf.
    #[default]
    pub stock: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Everyone in the panel keeps the catalog, and a product leaves it once it's sold out.
pub struct ProductPolicy;

#[policy]
impl ProductPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _product: &Product) -> bool {
        true
    }

    pub fn delete(_user: &User, product: &Product) -> Access {
        match product.stock {
            0 => Access::allow(),
            _ => Access::deny("Sell out a product before you delete it."),
        }
    }
}

#[factory(Product)]
pub struct ProductFactory;

impl ProductFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
        create!(Product {
            name: fake.words(3),
            sku: format!("SKU-{}", fake.unique().alphanumeric(6).to_uppercase()),
            price: fake.decimal(5..=500, 2),
        })
    }
}
# fn main() {}
```

Declare `mod product;` in `src/models/mod.rs` and export `Product`, `ProductFactory` and `ProductPolicy` with `pub use product::{Product, ProductFactory, ProductPolicy};`.

Run `cargo check`. The model and policy compile. `#[model]` gives `Product` a typed column for each field, such as `Product::price`, and the resource binds its fields and columns to them. [Authorization](../core-concepts/authorization.md) explains how those policy methods govern requests.

## The resource shows names, prices and stock

Generate the resource from the model:

```shell
laravel make:halogen-resource Product --generate
```

The command writes `src/admin/resources/products.rs`, exports it from the resources module and registers it on the panel. It also writes `tests/products_resource.rs` with smoke and snapshot tests. [Create a resource](../resources/create-a-resource.md) covers the generator's options.

The generator warns that it can't choose a field for `price`, because it doesn't infer a `Decimal` input. Replace the resource with this declaration:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::Icon;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    navigation_icon = Icon::Package,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            TextInput::new(Product::sku)
                .label("SKU")
                .required()
                .max_length(32)
                .unique(),
            TextInput::new(Product::price)
                .prefix("$")
                .required()
                .min_value(0.0), // [!code ++]
            TextInput::new(Product::stock).min_value(0).suffix("units"),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name)
                .description(Product::sku)
                .sortable()
                .searchable(),
            TextColumn::new(Product::price).money("USD").sortable(), // [!code ++]
            TextColumn::new(Product::stock).numeric(0).sortable(),
        ))
    }
}
# fn main() {}
```

The sidebar shows **Products**. Its list has Name, Price and Stock columns. [`TextInput`](../forms/text-input.md) accepts the decimal price, and [`TextColumn`](../tables/text-column.md) formats it in USD.

## The list and the form work

Open **Products** and try the resource:

1. Open the create form. Leave **Price** empty and press **Create**. The field shows a validation error.
2. Enter a name, SKU, price and stock of `5`, then create the product. Its edit page opens with a success toast.
3. Try creating another product with the same SKU. The SKU field rejects the duplicate.
4. Return to the list, search for part of the product's name and select the Price heading. The rows match the search and sort by price.
5. Check the product's row menu. Delete is unavailable while stock is positive. Edit its stock to `0` and save; Delete becomes available.

The last result comes from `ProductPolicy::delete`, which permits deletion only when stock is zero.

## The smoke test and snapshot pass

The generated test file contains these two tests:

```rust,no_run,test_harness {title="tests/products_resource.rs"}
//! `ProductResource` lists, creates, edits and deletes products, and keeps what a user
//! sees of its form and table in `tests/snapshots/products.user.json`.

use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn products_pass_the_smoke_test(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    // The users whom the policy denies, such as `[&viewer]`, once it denies anyone.
    assert_resource_smoke::<ProductResource>(&app, &user, [], async || {
        Product::factory().create().await
    })
    .await
}

#[laravel::test]
async fn products_keep_their_schema(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    assert_schema_snapshot::<ProductResource>(&user, "user").await
}
```

The quickstart's factory leaves stock at the database default of zero, so the smoke test's user can delete its records. It visits the list under each sort, opens the forms, updates a product, deletes it and creates another from its values.

Run the file:

```shell
cargo test --test products_resource
```

The snapshot assertion writes `tests/snapshots/products.user.json` and fails when the snapshot is missing. Review the file, then run the command again. Both tests pass with the saved snapshot. Commit it with your resource so later schema changes appear in review. [Smoke-test every resource](../testing/smoke-tests.md) explains the assertions.

## What you built

- A products table and model with typed columns.
- A policy that allows deletion only after stock reaches zero.
- A form and a searchable, sortable list.
- A smoke test and schema snapshot.

## Next

Continue with the [Tutorial](../tutorial/index.md) to build Shop's related records, shipping actions, View page and dashboard.
