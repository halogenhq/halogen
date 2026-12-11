---
title: Test the shop
description: Check the tutorial workflow with panel boot, five resource smoke tests, shipping assertions and per-role schema snapshots.
type: tutorial
related:
  - testing
  - testing/smoke-tests
  - testing/actions
  - testing/reference
prerequisites:
  - tutorial/dashboard
---

Verify the store workflow you built: catalog policies, customer and order operations, shipping rules and the visible order schema. These tests don't require the finished Shop's companion tags, account features or low-stock plugin.

![Shop's orders list, whose resource and shipping operations the tests exercise.](../../../art/orders-light.webp)

## Before you start

Finish [Build the shop's dashboard](dashboard.md). Keep the framework's isolated test application setup, including `refresh_database()`, and configure a disposable test database connection.

## The registered panel passes its boot check

Use the installer's boot test:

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


Run `cargo test --test panel_boots`. The assertion checks the panel's registered declarations, including relationship resources, labels and routes. Missing CategoryResource prevents the product relationship from acquiring its scope.

A boot failure identifies the registration or declaration to fix. It doesn't establish database indexes; those are inspected in the [deployment chapter](ship.md).

## Each built resource has request coverage

Write smoke checks for the five resources from these chapters:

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

Run `cargo test --test smoke`. The allowed user must be able to complete the resource lifecycle. Denied users exercise the operations their policies refuse: staff can't maintain the catalog or delete orders and customers.

OrderItemResource has no denied team role, so its test uses an empty denial list. Categories use their simple-resource modal workflow. Product and order factories supply their required related records.

The helper compares requests with policy answers. It cannot decide whether those answers are the business rules you intended. Direct outcome assertions below check the shipping rule independently.

## Shipping checks persistence and refusal

Write the action tests:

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


Run `cargo test --test mark_as_shipped`. The first test checks the toast and rereads the order's stored status and shipment time. The second proves that Delivered can't ship again. The third proves a mixed selection ships its open order and reports the skipped record.

The expected warning is **Mark as shipped: done for 1, skipped 1.** A success response without the stored update wouldn't satisfy these assertions. Keep both response and persistence checks when extending the action.

## Snapshots preserve each role's schema

Write the role-specific snapshots:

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


Run `cargo test --test schema_snapshots`. A missing or changed snapshot is written and the assertion fails for review. Read `tests/snapshots/orders.admin.json` and `orders.staff.json`, then rerun after accepting the intended values.

A snapshot records schema rather than proving every record ability. The order schema can match across roles while their delete outcomes differ. Keep the request tests alongside it.

Run `cargo test` for this tutorial application once the individual files pass. Keep PostgreSQL or MySQL test credentials able to create isolated test databases, following the framework's [testing guide](https://laravel.com/rust/docs/0.x/testing). Never point that setup at production.

The repository's finished Shop also expresses its cross-language smoke workflows as `HttpCases` from `conformance/http/smoke`. It includes companion resources beyond these five. Use the [testing reference](../testing/reference.md) when adopting that runner; the tutorial's focused tests don't require copying unrelated application files.

## What you built

- A boot assertion for the registered store panel.
- Smoke coverage for the five tutorial resources and role denials.
- Shipping assertions for success, refusal and mixed selections.
- Reviewable order-schema snapshots for both roles.

## Next

[Deploy the shop](ship.md)
