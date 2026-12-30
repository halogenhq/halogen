# Testing and Shipping

Test the store as each role, check its database and put it on a server.

## Introduction

In the [last chapter](actions-and-dashboard.md) you finished the features of Shop. In this one you write its tests, check its database and put it on a server.

## Testing the store

You write four tests: the panel starts, each resource works, only open orders ship, and each role sees what it should.

All four go in `tests/admin/`, which Cargo builds as [one test program](../testing/index.md#running-the-tests). When you add a file there, name it in `tests/admin/main.rs` too, as in `mod smoke;`. Cargo leaves out a file that `main.rs` doesn't name.

### Checking that the panel starts

The installer wrote this test for you. It fails if two parts of the panel don't fit together:

```rs title="tests/admin/panel_boots.rs"
//! The panel's resources, pages and widgets fit together, as its boot checks with the
//! application's configuration: their slugs, their labels, the resources of their
//! relationships' models and what each resource's builders found wrong.

use laravel::testing::prelude::*;

#[laravel::test]
fn panel_boots(_app: Application) {
    halogen::testing::assert_panel_boots(&app::admin::panel());
}
```

```sh
cargo test --test admin panel_boots
```

### Walking through every resource

`assert_resource_smoke` opens the list, Create and Edit pages of a resource, and creates, edits and deletes a record as an admin. For the staff, it checks only that they are refused wherever the policy says no:

```rs title="tests/admin/smoke.rs"
//! Each resource walked through its list, pages and writes by an admin, who holds
//! every ability, and refused to the staff where its policy keeps them out: the
//! catalog's writes and every delete.

use app::admin::resources::{
    CategoryResource, CustomerResource, OrderItemResource, OrderResource,
    ProductResource,
};
use app::models::{Category, Customer, Order, OrderItem, Product, User};
use halogen::testing::assert_resource_smoke;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admins_run_the_orders_that_staff_never_delete(
    app: Application,
) -> laravel::Result<()> {
    let (admin, staff) = (
        User::factory().create().await?,
        User::factory().staff().create().await?,
    );
    assert_resource_smoke::<OrderResource>(&app, &admin, [&staff], async || {
        Order::factory().create().await
    })
    .await
}

#[laravel::test]
async fn admins_run_the_customers_that_staff_never_delete(
    app: Application,
) -> laravel::Result<()> {
    let (admin, staff) = (
        User::factory().create().await?,
        User::factory().staff().create().await?,
    );
    assert_resource_smoke::<CustomerResource>(&app, &admin, [&staff], async || {
        Customer::factory().create().await
    })
    .await
}

#[laravel::test]
async fn admins_keep_the_products_that_staff_read(
    app: Application,
) -> laravel::Result<()> {
    let (admin, staff) = (
        User::factory().create().await?,
        User::factory().staff().create().await?,
    );
    assert_resource_smoke::<ProductResource>(&app, &admin, [&staff], async || {
        Product::factory().create().await
    })
    .await
}

#[laravel::test]
async fn admins_keep_the_categories_that_staff_read(
    app: Application,
) -> laravel::Result<()> {
    let (admin, staff) = (
        User::factory().create().await?,
        User::factory().staff().create().await?,
    );
    assert_resource_smoke::<CategoryResource>(&app, &admin, [&staff], async || {
        Category::factory().create().await
    })
    .await
}

#[laravel::test]
async fn the_team_keeps_the_orders_lines(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    assert_resource_smoke::<OrderItemResource>(&app, &admin, [], async || {
        OrderItem::factory().create().await
    })
    .await
}
```

```sh
cargo test --test admin smoke
```

Both roles may change the items of an order, so that line names no staff. The test doesn't open the View page or try what the staff are allowed to do. [Testing Resources](../testing/resources.md) shows how to test those.

### Testing the shipping rule

You wrote the rule about shipping yourself, so test it too. This file ships a pending order, tries to ship a delivered one, and ships a selection that holds one of each. The address uses the order's number, and the test then finds the order by its ID:

```rs title="tests/admin/mark_as_shipped.rs"
use app::admin::actions::{MarkAsShipped, MarkSelectedAsShipped};
use app::admin::resources::OrderResource;
use app::models::{Order, OrderStatus, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn staff_ship_a_pending_order(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = Order::factory().create().await?;
    let panel = app.halogen();

    panel
        .call_action::<OrderResource, MarkAsShipped>(&order.number, ())
        .acting_as(&staff)
        .from(&panel.index_url::<OrderResource>())
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(
            Status::Success,
            &format!("Order #{} shipped.", order.number),
        );

    let order = Order::find_or_fail(order.id).await?;
    assert_eq!(order.status, OrderStatus::Shipped);
    assert!(order.shipped_at.is_some());
    Ok(())
}

#[laravel::test]
async fn a_delivered_order_never_ships_again(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = create!(Order::factory() { status: OrderStatus::Delivered }).await?;

    app.halogen()
        .call_action::<OrderResource, MarkAsShipped>(&order.number, ())
        .acting_as(&staff)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn a_selection_ships_its_open_orders(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let pending = Order::factory().create().await?;
    let delivered = create!(Order::factory() { status: OrderStatus::Delivered }).await?;
    let panel = app.halogen();

    panel
        .call_bulk_action::<OrderResource, MarkSelectedAsShipped>(
            [&pending.number, &delivered.number],
            (),
        )
        .acting_as(&staff)
        .from(&panel.index_url::<OrderResource>())
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "Mark as shipped: done for 1, skipped 1");

    assert_eq!(
        Order::find_or_fail(pending.id).await?.status,
        OrderStatus::Shipped
    );
    Ok(())
}
```

```sh
cargo test --test admin mark_as_shipped
```

### Keeping an eye on what each role sees

A snapshot is a file that holds the form, the table and the actions of a resource, as one role sees them. If a change shows a field to the wrong role, the file changes too, and you see it in review:

```rs title="tests/admin/schema_snapshots.rs"
//! What each role sees of the orders, kept in `tests/snapshots/orders.<role>.json`: a
//! change to the form, the table or the actions that reaches a role shows in that role's
//! file.

use app::admin::resources::OrderResource;
use app::models::{Role, User};
use halogen::testing::assert_schema_snapshot;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admins_see_the_orders(_app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    assert_schema_snapshot::<OrderResource>(&admin, Role::Admin).await
}

#[laravel::test]
async fn staff_see_the_orders(_app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    assert_schema_snapshot::<OrderResource>(&staff, Role::Staff).await
}
```

```sh
cargo test --test admin schema_snapshots
```

The user decides what the snapshot holds, and the role only names the file. The first run writes `orders.admin.json` and `orders.staff.json` to `tests/snapshots/`. Read them and commit them, and then run all your tests with `cargo test`.

When you change the resource on purpose, the test fails once and writes the new version for you to review. [Testing](../testing/index.md) explains the other checks you may write.

## Checking the database

The tests don't tell you whether the store will be fast. The [doctor](../production/health-checks.md) compares your panel with your real database, and names the tables, columns and unique indexes that are missing:

```sh
laravel halogen:doctor
```

Counting a customer's orders gets slow without an index once the store has many, and so does sorting products by price. The doctor names both kinds when a table reaches 100,000 rows. You already know that the store will grow, so create a migration for them:

```sh
laravel make:migration index_the_lists_and_relations
```

Leave out any index that your database already has:

```rs title="database/migrations/2026_12_10_001000_index_the_lists_and_relations.rs"
use laravel::db::Transaction;

/// The indexes that `halogen:doctor` asks of the panel: the key of each relation, which
/// the counts, the filters and the items manager look records up by, and each column that
/// a list sorts by.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("orders", |table| {
            table.index(["customer_id"]);
            table.index(["total"]);
        })
        .await?;
    tx.schema()
        .alter("order_items", |table| {
            table.index(["order_id"]);
            table.index(["product_id"]);
        })
        .await?;
    tx.schema()
        .alter("products", |table| {
            table.index(["category_id"]);
            table.index(["price"]);
            table.index(["stock"]);
            table.index(["status"]);
        })
        .await?;
    tx.schema()
        .alter("customers", |table| {
            table.index(["country"]);
        })
        .await?;
    tx.schema()
        .alter("categories", |table| {
            table.index(["name"]);
        })
        .await
}
```

Run it and check again. With `--strict`, the command exits with status `1` if anything is left to fix, so you may use it in a script:

```sh
laravel migrate
laravel halogen:doctor --strict
```

## Putting the store on a server

### Building the application

Build the starter's frontend and the binary. Build on the same kind of system as your server:

```sh
npm ci
npm run build
cargo build --release
```

Copy `target/release/shop` and the `public/` directory to the server. The panel's own files are inside the binary.

The product photos are uploaded to storage, not built. Keep that directory from one release to the next.

### Setting the environment

Generate a key for the server, once:

```sh
./shop key:generate --show
```

Set it as `APP_KEY`, and use the same key for every release. Anything encrypted with the old key can't be read with another one.

Then set `DATABASE_URL` and these values:

```ini
APP_NAME=Shop
APP_ENV=production
APP_DEBUG=false
APP_URL=https://shop.example.com
QUEUE_CONNECTION=database
```

The Laravel [deployment guide](https://laravel.com/rust/docs/0.x/deployment) explains the address and port to listen on, and what to set behind a proxy.

### Starting the store

Create the tables and run the doctor on the server:

```sh
./shop migrate --force
./shop halogen:doctor --strict
```

Then start the application:

```sh
./shop
```

Shipping an order runs in the request itself. Work that you queue, such as an import, needs a second process with the same environment:

```sh
./shop queue:work
```

Let a process manager run both, so that they start again after a crash. Restart both each time you deploy.

:::warning
Never run the seeders or `migrate:fresh` on the server. Create a real account for each person, with a password of their own and the right role.
:::

### Signing in

Open `https://shop.example.com/admin` and sign in as an admin. Look at the dashboard, open an order and check its items. Then sign in as a member of the staff and open `/admin/products/create`. The answer should be `403`.

## Next steps

The store is running. These pages take you further:

- [Deployment](../production/deployment.md) covers backups, storage and monitoring.
- [Global Search](../resources/global-search.md) finds any record from anywhere in the panel.
- [Importing](../resources/importing.md) and [Exporting](../resources/exporting.md) move records in and out.
- [Multi-Factor Authentication](../users/multi-factor-authentication.md) protects the accounts of your team.
