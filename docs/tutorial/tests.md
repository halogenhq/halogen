---
title: Test the shop
description: Integrate Shop's companion features, then test panel boot, resource workflows, shipping rules and each role's schema.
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

Complete Shop's supporting features and check the application with boot, smoke, shipping and schema tests. The tests use isolated databases and send requests through the panel. At the end, you have the finished Shop configuration and checks to run in CI.

## Before you start

Finish [Build the shop's dashboard](dashboard.md), ending with the three registered widgets; keep `refresh_database()` in `src/testing.rs` and a working `DATABASE_URL`.

## The application includes Shop's companion features

Use the [complete Shop files](https://github.com/halogenhq/halogen/tree/main/examples/shop) from the same release or development commit as these docs. Copy whole files from the paths below into the matching application paths. Preserve your package name, database feature and environment.

| Part of the application | Files to copy | Feature guide |
|---|---|---|
| Product tags and in-form tag creation | `src/models/tag.rs`, `src/admin/resources/tags.rs`, and the tag and product-tag migrations | [Relationship selects](../forms/relationship-select.md#selectbelongs_to_many) |
| Product View page, admin-only cost and lazy search-engine details | `src/models/product.rs`, `src/admin/resources/products.rs`, and the product-extension migrations | [Entry basics](../infolists/entry-basics.md) |
| Customer-country form action | `src/admin/actions/use_customer_country.rs`, the actions module and the orders resource | [Form actions](../forms/form-actions.md) |
| Profiles, password reset, verified email changes and second factors | `src/models/user.rs`, `src/admin/pages/`, and the locale and second-factor migrations | [Profile and account page](../users-and-access/profile.md), [Multi-factor authentication](../users-and-access/mfa.md) |
| Notification bell | `src/models/database_notification.rs` and its migration | [Database notifications](../notifications/database.md) |
| Admin low-stock notice and CSV download | `src/admin/plugins/`, including `stock_alerts/dist/` | [Build a plugin](../extending/build-a-plugin.md) |

Copy the full [models directory](https://github.com/halogenhq/halogen/tree/main/examples/shop/src/models) and the remaining [migrations](https://github.com/halogenhq/halogen/tree/main/examples/shop/database/migrations). They include token and OAuth storage, customer preferences, delivery fields and the supporting models used by other documentation samples. Keep migrations already written under their existing names; don't copy a second migration that creates the same table. Leave the index migration `2026_12_10_001000_index_the_lists_and_relations.rs` for [Ship it](ship.md#the-indexes-it-asks-for).

Copy the companion's `src/admin/` directory for its resource, page, action and plugin declarations. Its dashboard and widgets match those you wrote. Keep your policy files and the existing module declarations in `src/lib.rs`. The supporting models include tenancy, activity, discussion and collaboration data, but the running panel doesn't enable those features.

Use this final panel registration in `src/admin/mod.rs`, retaining its `pub mod` declarations:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::auth::{AppAuthentication, EmailAuthentication, MultiFactorAuthentication, PasskeyAuthentication};
use halogen::form::FormDefaults;
use halogen::{Colors, Icon, NavigationGroup, Panel};
use halogen_react::React;

use crate::admin::{dashboard, pages, plugins, resources};
use crate::models::{AccessToken, DatabaseNotification, OAuthClient, User};
use crate::policies::AdminPolicy;

/// A group of the sidebar, which each resource joins by value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::HasLabel)]
pub enum Department {
    Sales,
    Catalog,
}

/// The shop's panel at `/admin`, where the team ships the orders and keeps the catalog.
pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .access_tokens::<AccessToken>()
        .oauth_store::<OAuthClient>()
        .mcp(halogen::ai::Mcp::new().oauth())
        .brand_logo("/logo.svg")
        .dark_mode_brand_logo("/logo-dark.svg")
        .brand_logo_height("1.75rem")
        .favicon("/favicon.svg")
        .colors(Colors::new().primary("#3654d5"))
        .navigation_groups([
            NavigationGroup::new(Department::Sales).icon(Icon::ShoppingCart),
            NavigationGroup::new(Department::Catalog).icon(Icon::Store),
        ])
        // The team resets a forgotten password, and a new address on the profile changes once its link is
        // opened, since the address is where resets and codes go.
        .password_reset()
        .email_change_verification()
        .profile::<pages::ProfilePage>()
        // A second factor that each member of the team turns on from their profile.
        .multi_factor_authentication(
            MultiFactorAuthentication::new()
                .app(AppAuthentication::new().recoverable())
                .email(EmailAuthentication::new())
                .passkeys(PasskeyAuthentication::new()),
        )
        // Orders are placed and shipped to the minute.
        .form_defaults(FormDefaults::new().without_seconds())
        // The bell keeps what waits for each member of the team, such as a product that runs low.
        .database_notifications::<DatabaseNotification>()
        .dashboard::<dashboard::ShopDashboard>()
        .resource::<resources::OrderResource>()
        .resource::<resources::CustomerResource>()
        .resource::<resources::ProductResource>()
        .resource::<resources::CategoryResource>()
        .resource::<resources::OrderItemResource>()
        .resource::<resources::TagResource>()
        .plugin::<plugins::StockAlerts>()
}
# fn main() {}
```

The token and OAuth stores support the profile's AI-access controls. The panel registers an OAuth-enabled MCP endpoint; authenticated MCP calls return `501`. Copy the companion's public logos and favicon and its `tests/customer_view.rs`, `tests/product_view.rs` and `tests/stock_alerts_plugin.rs`. The plugin embeds its committed asset module from `src/admin/plugins/stock_alerts/dist/`.

Apply migrations and check the application:

```shell
laravel migrate
cargo check
```

As Olivia, open a product's View page and check its cost. As Sam, open the same page: the cost is absent. Olivia also sees the low-stock notice. The user menu opens **Profile**, and the bell opens the signed-in user's notifications.

## The panel passes its boot check

Use this test in `tests/panel_boots.rs`, generated during [Set up the shop](set-up.md):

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

Run the test:

```shell
cargo test --test panel_boots
```

A passing run has this shape:

```text
running 1 test
test panel_boots ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

To check its failure, remove `.resource::<resources::CategoryResource>()` from the panel and run it again. The product resource requires that registration for its category field and column:

```text
the panel at `/admin` can't boot:
- the `products` resource's `category_id` relates to a model that the panel has no resource for: add that model's resource, whose query scope and policy bound the records it offers and writes
- the `products` resource's `category` relates to a model that the panel has no resource for: add that model's resource, whose query scope and policy bound the records it offers and writes
```

Restore the registration and rerun the test. `assert_panel_boots` reports configuration problems together, before any resource requests run.

## Each resource passes its workflow checks

Write `tests/smoke.rs`:

```rust,no_run,test_harness {title="tests/smoke.rs"}
//! Each resource walked through its list, pages and writes by an admin, who holds every
//! ability, and refused to the staff where its policy keeps them out: the catalog's
//! writes and every delete.

use app::admin::resources::{
    CategoryResource, CustomerResource, OrderItemResource, OrderResource, ProductResource,
    TagResource,
};
use app::models::{Category, Customer, Order, OrderItem, Product, Tag, User};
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

#[laravel::test]
async fn admins_keep_the_tags_that_staff_read(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let staff = User::factory().staff().create().await?;
    assert_resource_smoke::<TagResource>(&app, &admin, [&staff], async || {
        Tag::factory().create().await
    })
    .await
}
```

Run the resource tests:

```shell
cargo test --test smoke
```

All six should pass. For the admin, `assert_resource_smoke` visits lists under tabs, filters and sorts, opens forms, updates a record, deletes it and creates a replacement. For each denied user, it checks the operations that the policy denies. The item policy denies no team member, so its test supplies an empty denied-user list.

These checks compare requests with the policy's answers. They don't establish that the policy expresses your intended business rule. Test the shipping rule directly in the next step.

## Shipping tests check both the response and stored order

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

The first ships a pending order as staff, checks the success toast and reads back its status and shipment time. The second calls the action on a delivered order and expects `403`. The third selects a pending and delivered order, then checks the warning toast and the pending order's saved status.

```shell
cargo test --test mark_as_shipped
```

All three should pass. To inspect an assertion failure, change the third test's expected toast to “Mark as shipped: 1 done.” and rerun it:

```text
expected the Warning toast "Mark as shipped: 1 done.", but the page shows [{"title":"Mark as shipped: done for 1, skipped 1.", ...
```

Restore the expected toast and rerun the file. `assert_halogen()` checks page props against the schema types before the page assertions inspect them.

## Schema snapshots record each role's view

Write the per-role snapshot tests:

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

Run them:

```shell
cargo test --test schema_snapshots
```

A missing or different snapshot is written to `tests/snapshots/`, and its test fails so you can review the file. Inspect `orders.admin.json` and `orders.staff.json`, then run the command again. With the reviewed files in place, both tests should pass. Commit them with the application when you commit your work.

The snapshots normalize application URLs and time-dependent values. Shop's order schemas match across roles; its record abilities still differ. A field restricted to one role would produce a schema difference.

## The application passes the combined test run

```shell
cargo test
```

Check that the boot, six smoke, three shipping and two snapshot tests pass together with the companion tests. Each database test uses an isolated database; on PostgreSQL and MySQL the connection's user must be allowed to create databases. Use this command in CI. [Testing](../testing/index.md) covers the helpers for other panel workflows.

## What you built

- The companion catalog and account features, notification bell and low-stock plugin.
- A test of the panel's boot configuration.
- Smoke checks for all six resources and the staff's denied operations.
- Shipping tests for successful, denied and mixed-selection runs.
- Reviewed schema snapshots for both team roles.

## Next

[Ship it](ship.md)
