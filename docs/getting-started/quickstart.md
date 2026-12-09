---
title: Quickstart
description: In 15 minutes, a products resource with a list, a form, a policy and a passing smoke test, in an app with Halogen installed.
type: tutorial
related:
  - getting-started/installation
  - tutorial/index
  - resources/create-a-resource
  - testing/smoke-tests
prerequisites:
  - getting-started/installation
---

Build a products resource with a searchable list, a validated form and a policy, then run its smoke test. Allow about 15 minutes after installation. The [tutorial](../tutorial/index.md) builds a whole store; this page builds one resource.

## Before you start

You followed [Installation](installation.md): Halogen is installed, you can log in at `/admin`, and `laravel dev` is running.

## The products have a table

```shell
laravel make:migration create_products_table
```

`make:migration` writes a file in `database/migrations` named after the time you ran it. Fill it in:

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

```shell
laravel migrate
```

The command lists the migration it ran.

## A product is a model with a policy

The model reads and writes the table, the policy decides who may do what with its records, and the factory makes records for tests:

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

halogen::columns!(Product);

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

`halogen::columns!(Product)` binds the model's typed columns, such as `Product::name`, to Halogen's builders. `#[default]` marks `stock` as a column the table fills, so a create may leave it out. Declare the module in `src/models/mod.rs` and export the three types: `mod product;` and `pub use product::{Product, ProductFactory, ProductPolicy};`.

## The generator writes the resource

```shell
laravel make:halogen-resource Product --generate
```

The generator finds `Product` through your crate's modules, and `ProductPolicy` beside it. It writes:

- `src/admin/resources/products.rs`, the resource, with a form field and a table column for each column whose type it knows;
- its export from `src/admin/resources/mod.rs`, and `.resource::<resources::ProductResource>()` at the end of the panel's resources in `src/admin/mod.rs`;
- `tests/products_resource.rs`, with the resource's smoke test and schema snapshot.

It warns about `price`: "No form field for `price`: Halogen can't edit its type yet, so add one by hand if you need it." The generator picks fields by type, and doesn't pick one for a `Decimal`.

## The resource takes the price

Open `src/admin/resources/products.rs` and shape it. A `TextInput` edits a `Decimal` as a number, and `money("USD")` writes it as dollars in the list:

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

Each builder takes a typed column and accepts only the columns it can show: `TextInput::new(Product::stock).max_length(32)` doesn't compile, since a length belongs to text. The resource calls the policy's four methods directly, so a policy without one doesn't compile either.

## The list and the form work

`laravel dev` rebuilds the app when you save. Open `/admin`: the sidebar has **Products**.

1. Press **New product**. Leave the price empty and press **Create**: the field shows its error, and nothing is saved.
2. Fill in a name, a SKU and a price, and create the product. The panel opens its edit page and confirms the save in a toast.
3. Create a second product with the same SKU: the SKU field says the value is taken.
4. Back on the list, type part of a name into the search, and click **Price** to sort by it.
5. Open a row's menu. A product with stock offers no Delete, since the policy refuses it; set its stock to `0`, and Delete appears.

## The smoke test passes

The generator's test exercises the whole resource in one call: it opens the list under each sort, visits the create and edit pages, saves, deletes and creates again, as a user from your `User` factory:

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

The factory leaves `stock` at `0`, so the smoke test's user may delete its products. Run the file twice:

```shell
cargo test --test products_resource
```

The first run writes `tests/snapshots/products.user.json`, what a user sees of the form and the table, and fails to tell you so. The second run passes both tests. Commit the snapshot, and every later change to what the resource shows appears in that file's diff.

## What you built

- A table, a model with typed columns, a policy and a factory for products.
- A resource, drafted by the generator and shaped by hand, with a validated form and a searchable, sortable list.
- A smoke test and a schema snapshot that pass.

## Next

- [Build Shop](../tutorial/index.md) in the tutorial, for relations, actions, a View page, a dashboard and a release.
- [Create a resource](../resources/create-a-resource.md) covers everything the generator writes and its flags.
- [Smoke-test every resource](../testing/smoke-tests.md) covers the smoke test, the boot check and snapshots per role.
