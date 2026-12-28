# Quickstart

Add a product list and form to your panel, from the database table to a passing test.

## Introduction

In this guide you add products to a panel. Your team will be able to list, search, create, edit and delete them. You need an application with [Halogen installed](installation.md) and no `products` table.

If you would rather build a whole store, start with the [tutorial](../tutorial/catalog.md). It has a products table of its own, so use a separate application for it.

## Creating the model

First, create a migration for the products table:

```sh
laravel make:migration create_products_table
```

Keep the filename that the command gives you, and describe the table:

```rs title="database/migrations/2026_12_10_090000_create_products_table.rs"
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
```

Then run it:

```sh
laravel migrate
```

Next, write the model and a factory, which your test will use to make products:

```rs title="src/models/product.rs"
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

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
```

Declare `mod product;` in `src/models/mod.rs`, and export `Product` and `ProductFactory` from it.

## Generating the resource

A [resource](../resources/index.md) gives a model its pages in the panel. The command reads your model and its table, and writes the fields and columns for you. It leaves out of the form what a user never fills in, such as the ID and the dates:

```sh
laravel make:halogen-resource Product
```

The command writes the resource and a test, and registers the resource in your panel. The model has no policy, so the command asks who may manage the products and writes the answer in `src/policies/product.rs`. Choose **Everyone who may open the panel**.

Start your application with `laravel dev`, open `/admin` and choose **Products**. The list is empty, and the form already works.

## Changing the form

Change the generated form so that the price has a dollar sign, the stock has a unit and neither can be negative:

```rs title="src/admin/resources/products.rs" preview="An empty form with a name, an SKU, a price with a dollar sign and a stock field with a units suffix."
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
            .min_value(0.0),
        TextInput::new(Product::stock).min_value(0).suffix("units"),
    ))
}
```

Each field comes from the model. `Product::price` is a decimal, so Halogen accepts only numbers and keeps every digit as it was typed. A user who saves the form without a price sees an error under that field.

[Forms](../forms/index.md) lists the other fields you may use.

## Changing the table

Next, decide what the list shows. This table puts the SKU under the name, formats the price and lets your team sort and search:

```rs title="src/admin/resources/products.rs" preview="A list of three products with the SKU under each name, prices in dollars and the units in stock."
fn table(table: Table<Product>) -> Table<Product> {
    table.columns((
        TextColumn::new(Product::name)
            .description(Product::sku)
            .sortable()
            .searchable(),
        TextColumn::new(Product::price).money("USD").sortable(),
        TextColumn::new(Product::stock).numeric(0).sortable(),
    ))
}
```

Create a product called "Desk Lamp" with the SKU `LAMP-01`, a price of 25 and 5 in stock. Then try a second product with the same SKU. The form keeps what you typed and says that the SKU is taken.

## Choosing who may do what

A resource asks its [policy](../users/policies.md) before every page and every change. Yours says yes to everything. Change it so that a product can only be deleted once it has sold out:

```rs title="src/policies/product.rs"
use laravel::auth::{Access, policy};

use crate::models::{Product, User};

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

    /// A product leaves the catalog once it has sold out.
    pub fn delete(_user: &User, product: &Product) -> Access {
        match product.stock {
            0 => Access::allow(),
            _ => Access::deny("Sell out a product before you delete it."),
        }
    }
}
```

Open the row menu of the desk lamp. **Delete** is missing, because the policy refuses it. Edit the lamp, set its stock to 0, and **Delete** is there.

The policy is also asked when a request arrives, so nobody can delete the product by calling its address.

## Running the test

The generated test opens the list and the form, and creates, edits and deletes a product. It also keeps a snapshot of the form and table, so a later change to them shows up in review:

```rs title="tests/products_resource.rs"
//! `ProductResource` lists, creates, edits and deletes products, and keeps what a
//! user sees of its form and table in `tests/snapshots/products.user.json`.

use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::{assert_resource_smoke, assert_schema_snapshot};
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

Run it:

```sh
cargo test --test products_resource
```

The first run writes the snapshot to `tests/snapshots/products.user.json` and fails, so that you look at it. Run the test again and it passes. Commit the snapshot with your code.

## Next steps

- The [tutorial](../tutorial/catalog.md) builds a store with photos, categories, orders and a dashboard.
- [Fields](../forms/fields.md) and [Columns](../tables/columns.md) explain what every field and column can do.
- [How It Works](how-it-works.md) follows a request through the panel.
