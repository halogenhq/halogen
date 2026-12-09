---
title: Testing
description: Test panel behavior with typed HTTP helpers, resource smoke tests, schema snapshots and assertions on framework fakes.
type: concept
related:
  - testing/set-up
  - testing/smoke-tests
  - testing/resources
  - testing/reference
prerequisites:
  - core-concepts/request-lifecycle
---

A panel test sends an HTTP request as a user and checks what that user can see or change. `halogen::testing` supplies requests typed by your resources, models and actions, together with page assertions and checks on framework fakes.

```mermaid
flowchart LR
    Request[Typed test request] --> Policy[Authorization]
    Policy --> Page[Page props]
    Policy --> Validation[Write validation]
    Validation --> Write[Transaction]
    Page --> Response[Response assertions]
    Write --> Response
```

The request passes through authorization before it reads page props or validates a write. Writes run in a transaction; response assertions check the result. Events, notifications and queued work can be checked separately through fakes.

## A first test

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, OrderStatus, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn staff_see_the_pending_orders(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let pending = Order::factory().create().await?;
    let shipped = create!(Order::factory() { status: OrderStatus::Shipped }).await?;

    app.halogen()
        .query([("tab", "pending")])
        .index::<OrderResource>()
        .acting_as(&staff)
        .await
        .assert_halogen()
        .resource::<OrderResource>()
        .assert_table_column_exists(Order::number)
        .assert_can_see_table_records([&pending.number])
        .assert_can_not_see_table_records([&shipped.number]);
    Ok(())
}
```

`app.halogen()` selects the default panel, `index` selects the resource, and `acting_as` authenticates the request. `assert_halogen()` checks the response's page props before the assertions read them. Record assertions use route keys: Shop's orders use their numbers.

## The compiler checks the test

Resource and column types keep a test tied to the model it exercises. Action helpers require the resource's action trait and the action's input type. Run `cargo test --no-run` to check these relationships. Whether the panel registers the action is checked when the request runs.

## Halogen checks the whole, you test the specifics

Start with the [boot check](smoke-tests.md#check-that-the-panel-boots), a [smoke test](smoke-tests.md) for each resource, and a [schema snapshot per role](authorization.md#keep-each-roles-view-in-a-snapshot). Together they check configuration, the resource's basic pages and writes, and the schema each role receives.

Add focused tests for your application's decisions: who may ship an order, which records a tab includes, or what a widget totals. Keep them beside the feature's other tests, such as `tests/orders.rs`, and cover every role whose behavior differs.

## Fakes and browsers

Use framework fakes for events, mail, notifications, broadcasts and queued work. Use a [browser test](browser-tests.md) for interactions such as keyboard shortcuts and optimistic rollback, which page props alone cannot prove.

## Guides

- [Set up tests](set-up.md)
- [Smoke-test every resource](smoke-tests.md)
- [Test resource pages and writes](resources.md)
- [Test forms](forms.md)
- [Test tables](tables.md)
- [Test actions](actions.md)
- [Test authorization](authorization.md)
- [Test pages, dashboards and widgets](pages-and-widgets.md)
- [Test events, notifications and realtime](events-and-notifications.md)
- [Test account flows](accounts.md)
- [Test exports and imports](exports-and-imports.md)
- [Test plugins, stores and renderers](extensions.md)
- [Test tenant isolation](tenancy.md)
- [Test the MCP server, the API and the assistant](ai-and-api.md)
- [Test in a browser](browser-tests.md)

## Reference

- [`halogen::testing`](reference.md): request helpers, assertions and contract checks.
