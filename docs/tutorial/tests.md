---
title: Test the shop
description: Test Shop with the panel's boot check, a smoke test per resource and role, feature tests of Mark as shipped and per-role schema snapshots.
type: tutorial
related:
  - testing/index
  - testing/smoke-tests
  - testing/actions
  - testing/reference
  - tutorial/ship
prerequisites:
  - tutorial/dashboard
---

Check Shop with four test files: the panel's boot check, resource smoke tests, shipping tests and schema snapshots for each role. The tests send requests through the panel and check its responses and stored orders. At the end, `cargo test` runs eleven tests and they all pass.

## Before you start

You finished [Build the shop's dashboard](dashboard.md). The starter app's `src/testing.rs` uses `refresh_database()` to borrow an isolated database built from your migrations. `DATABASE_URL` supplies its connection and base name. On PostgreSQL and MySQL, the database user needs the right to create databases.

## The panel boots in a test

The installer wrote `tests/panel_boots.rs` in [Set up the shop](set-up.md). Shop keeps it with a comment of its own:

```rust,no_run,test_harness {title="tests/panel_boots.rs"}
//! The panel's resources, pages and widgets fit together, as its boot checks with the
//! application's configuration: their slugs, their labels, the resources of their
//! relationships' models and what each resource's builders found wrong.

use laravel::testing::prelude::*;

#[laravel::test]
fn panel_boots(_app: Application) {
    halogen::testing::assert_panel_boots(&app::admin::panel());
}
```

`assert_panel_boots` runs the checks that the panel runs as the app starts, and panics with every problem it finds. Run it:

```shell
cargo test --test panel_boots
```

```text
running 1 test
test panel_boots ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

To see it fail, take `.resource::<resources::CategoryResource>()` out of the panel and run it again. The product's category select and its category column read through the categories' resource, so the test fails with every problem at once:

```text
the panel at `/admin` can't boot:
- the `products` resource's `category_id` relates to a model that the panel has no resource for: add that model's resource, whose query scope and policy bound the records it offers and writes
- the `products` resource's `category` relates to a model that the panel has no resource for: add that model's resource, whose query scope and policy bound the records it offers and writes
```

Two resources on one slug, or a form that could leave out a required column, fail it in the same way, before a deploy does. Put the line back.

## Each resource passes its smoke test

`assert_resource_smoke` exercises a whole resource in one call, logged in as a user who holds every ability: it opens the list on each tab, under each filter and sorted by each sortable column, visits the create and edit pages, saves the edit page, deletes a record, and creates one again. Then, for each user in its second list, it makes a record and checks that the panel refuses that user exactly what the policy refuses them. Write one test per resource:

```rust,no_run,test_harness {title="tests/smoke.rs"}
//! Each resource walked through its list, pages and writes by an admin, who holds every
//! ability, and refused to the staff where its policy keeps them out: the catalog's
//! writes and every delete.

use app::admin::resources::{
    CategoryResource, CustomerResource, OrderItemResource, OrderResource, ProductResource,
};
use app::models::{Category, Customer, Order, OrderItem, Product, User};
use halogen::testing::prelude::*;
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

The factories from the models' files make the records. `User::factory()` makes an admin, and `.staff()` one of the staff. Each test names the resource as a type. A resource missing from the panel fails when the test sends its requests. The order items' policy refuses nobody, so their test lists no denied user.

```shell
cargo test --test smoke
```

The five tests pass. A smoke test asks the policy what each denied user is refused, and checks that the panel refuses exactly that, so it catches a page or a write that slips past the policy. It doesn't judge the rules themselves: a `ProductPolicy::update` that let the staff edit products would pass it, as long as the staff are still refused something, such as `delete`. A rule that matters gets a test of its own, as shipping does next. When a step fails, the panic names it, with the status the panel answered and where it led.

## Shipping is tested

A smoke test shows that a resource works at all. What an action does belongs in a test of its own. `app.halogen()` sends the panel's requests by type: `call_action::<OrderResource, MarkAsShipped>(key, input)` runs the action as its button does, on the record with that route key, with the action's input:

```rust,no_run,test_harness {title="tests/mark_as_shipped.rs"}
//! The team ships the open orders from the list, one at a time or a selection at once,
//! and an order that has left the warehouse never ships twice.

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
    let order = create!(Order::factory() { number: "10263" }).await?;
    let panel = app.halogen();

    panel
        .call_action::<OrderResource, MarkAsShipped>(&order.number, ())
        .acting_as(&staff)
        .from(&panel.index_url::<OrderResource>())
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Order #10263 shipped.");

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
        .assert_notified(Status::Warning, "Mark as shipped: done for 1, skipped 1.");

    assert_eq!(
        Order::find_or_fail(pending.id).await?.status,
        OrderStatus::Shipped
    );
    Ok(())
}
```

- The first test runs the action from the orders list, as the button does, follows the panel back to the list, and reads the toast with `assert_notified`. It then reads the order from the database.
- The second sends the run that no page offers, for a delivered order, and expects `403`: the server asks `OrderPolicy::ship` whatever the page showed.
- The third runs the bulk action on a selection of two, and reads the toast that sums the run up.

`assert_halogen()` reads the page out of the response and checks its props against the types the renderer is built from, so a test of a page also fails when its props drift. Its assertions take Filament's names in snake case.

```shell
cargo test --test mark_as_shipped
```

The three tests pass. A failing assertion says what it expected and what the page held. Change the expected toast of the third test to "Mark as shipped: 1 done." and run it again:

```text
expected the Warning toast "Mark as shipped: 1 done.", but the page shows [{"title":"Mark as shipped: done for 1, skipped 1.", ...
```

Put the expected toast back.

## Each role's view is kept in a file

`assert_schema_snapshot` keeps what a role sees of a resource, its form, its table and its actions, in a file under `tests/snapshots/`. When the file is missing or differs, the test writes it and fails, naming it, for you to review the change and commit the file. Write one test per role:

```rust,no_run,test_harness {title="tests/schema_snapshots.rs"}
//! What each role sees of the orders, kept in `tests/snapshots/orders.<role>.json`: a
//! change to the form, the table or the actions that reaches a role shows in that role's
//! file.

use app::admin::resources::OrderResource;
use app::models::{Role, User};
use halogen::testing::prelude::*;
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

`Role::Admin` serializes as `admin`, which names the file `orders.admin.json`. Run the tests twice:

```shell
cargo test --test schema_snapshots
```

The first run fails twice, once per file, each with "didn't exist and has been written; review and commit it". The second passes. Read `tests/snapshots/orders.admin.json`: it holds the form's fields and the table's columns, tabs and actions, with URLs written as `{APP_URL}` and anything time-dependent redacted, so it reads the same on every machine. Both roles see the same schema, since Shop's policies decide what each user may do to a record rather than what the page shows. A field that only admins see would appear in `orders.admin.json` alone, and a pull request that changes either file shows the change for review.

## Every test runs together

```shell
cargo test
```

`cargo test` runs the four files, eleven tests in all, each in its own database, and they pass. Run the same command in CI on every change. [Testing](../testing/index.md) covers the rest of `halogen::testing`: forms and validation errors, tables, uploads, exports and the other actions.

## What you built

- The boot check as a test, which catches what would stop the panel from starting.
- A smoke test per resource that also checks what the staff are refused.
- Feature tests of `MarkAsShipped` and `MarkSelectedAsShipped`, for an open order, a delivered one and a mixed selection.
- Snapshots of what each role sees of the orders, committed beside the tests.

## Next

[Ship it](ship.md) checks the shop against its database and builds the release.
