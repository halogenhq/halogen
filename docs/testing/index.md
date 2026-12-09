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

You test a panel as you test the rest of a Laravel for Rust application: a feature test sends a request as some user and asserts on the response. Every page of a panel is an Inertia response and every write an HTTP request, so a test reaches each decision the server makes, from the policy to the transaction. `halogen::testing` adds the panel's half of those tests, typed by your own resources, models and actions.

```mermaid
flowchart LR
    Request[Typed test request] --> Policy[Authorization]
    Policy --> Page[Page props]
    Policy --> Validation[Write validation]
    Validation --> Write[Transaction]
    Page --> Response[Response assertions]
    Write --> Response
```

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

`app.halogen()` builds the request from the resource's type, `acting_as` logs the user in, and `assert_halogen()` checks the page's props against the types the renderer is built from before the assertions read them.

## The compiler checks the test

The helpers take your types, not strings: a resource, a model's column, an action, a widget. A test that names another model’s column, an action that does not implement the resource’s action trait, or an unsupported widget data type fails to compile. Compile tests with `cargo test --no-run`. Whether an action is registered on the resource is checked when its request runs. A prop renamed on the server fails every test that reads its page, as the renderer's type check does.

## Halogen checks the whole, you test the specifics

Three checks cover what every panel needs, in one call each:

- the [boot check](smoke-tests.md#check-that-the-panel-boots), which `halogen:install` puts in `tests/panel_boots.rs`, reports configuration problems without serving a request;
- a [smoke test](smoke-tests.md) per resource walks its list, pages and writes as one user, and checks that the panel refuses each other role exactly what its policy denies;
- a [schema snapshot](authorization.md#keep-each-roles-view-in-a-snapshot) per role keeps what each role sees of a resource in a file, so a change that widens it shows in review.

Your own tests then cover what your configuration decides: who may ship an order, what a tab counts, what an action writes, what a widget sums. Put each beside the tests of the feature it belongs to, as `tests/orders.rs`, and test it as each role that sees it differently. Leave out what Halogen proves itself.

## Fakes and browsers

What a request sets off beyond its response, its events, notifications, broadcasts, queued batches and mail, is read through the framework's fakes, with assertions that know Halogen's events and notifications. What the browser decides alone, such as key bindings or an optimistic change that rolls back, needs a [browser test](browser-tests.md).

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

- [`halogen::testing`](reference.md): every request helper and assertion, grouped
