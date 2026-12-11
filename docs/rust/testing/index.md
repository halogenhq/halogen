---
title: Testing a panel
description: Choose HTTP tests, framework fakes and browser checks for your panel’s behavior.
type: explanation
related:
  - testing/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/request-lifecycle
---

Panel tests prove what each user can see and change. Start with [the request lifecycle](../concepts/request-lifecycle.md), then choose a test boundary: HTTP for server decisions, fakes for side effects, or a browser for interaction.

## A first request

```mermaid
flowchart LR
    Request[Typed test request] --> Policy[Authorization]
    Policy --> Page[Page props]
    Policy --> Validation[Write validation]
    Validation --> Write[Transaction]
    Page --> Response[Response assertions]
    Write --> Response
```

The request reaches policy checks before it reads page props or validates a write. Writes reach response assertions after their transaction. Fakes inspect resulting side effects.

Import both testing preludes. `app.halogen()` selects the registered panel, a resource helper builds its request and `acting_as` selects the user. Record assertions use route keys.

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

## Why it works this way

Halogen tests your declarations through the same HTTP and policy path as the panel. Typed helpers tie columns, resources and action inputs together. This serves the same purpose as Filament’s component tests while exercising Halogen’s server and Inertia boundary.

Begin with boot checks, resource smoke tests and role snapshots. Add domain-specific refusals, writes and queries beside the feature they belong to. Shared machinery belongs to Halogen’s conformance suites. Browser tests cover focus, keyboard behavior, optimistic rollback and rendering.

## Guides

- [Set up tests](set-up.md)
- [Smoke-test every resource](smoke-tests.md)
- [Test resource pages and writes](resources.md)
- [Test forms](forms.md)
- [Test tables](tables.md)
- [Test actions](actions.md)
- [Test authorization](authorization.md)
- [Test pages, dashboards and widgets](pages-and-widgets.md)
- [Test events, notifications and collaboration](events-and-notifications.md)
- [Test account flows](accounts.md)
- [Test exports and imports](exports-and-imports.md)
- [Test server extensions and stores](extensions.md)
- [Test tenant isolation](tenancy.md)
- [Test the MCP server](mcp.md)
- [Test the HTTP API](http-api.md)
- [Test the assistant](assistant.md)
- [Test in a browser](browser-tests.md)

## Reference

- [Testing helpers and assertions](reference.md): requests, schema assertions, fakes and HTTP cases.

## See also

- Explanation: [The life of a write](../concepts/writes.md)
- How-to: [Test frontend contracts and accessibility](../../shared/frontend-conformance.md)
- Reference: [Server events](../reference/events.md)
