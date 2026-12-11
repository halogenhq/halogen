---
title: Serve an MCP server
description: Expose resource reads and selected writes through MCP, with field exclusions, confirmation, tenant boundaries and rate limits.
type: how-to
related:
  - integrations/access
  - shared/mcp-tools
  - shared/connect-clients
  - testing/mcp
prerequisites:
  - integrations
roadmap: [P55]
---

Expose order reads and selected shipping operations through MCP under the caller's policies. Register [credential storage](access.md) and read [the interface boundaries](index.md) before exposing writes.

## Enable the server

Enable MCP on a resource-bearing panel:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen::ai::Mcp;
use halogen_react::React;

use crate::admin::resources::{
    CategoryResource, CustomerResource, OrderResource, ProductResource,
};
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .resource::<OrderResource>()
        .resource::<CustomerResource>()
        .resource::<ProductResource>()
        .resource::<CategoryResource>()
        .mcp(Mcp::new())
}
# fn main() {}
```

`Panel::mcp` registers `POST {panel}/mcp`, and `{panel}/{tenant}/mcp` under a tenant, among the panel's own routes, with OAuth's well-known metadata beside them. The route authenticates bearer credentials rather than session cookies: personal tokens and OAuth tokens identify the user. It is a separate door from the browser's routes and the [HTTP API](http-api.md), into the same access boundary, so each resource opens to clients only what it declares below. The shared [MCP tools reference](../../shared/mcp-tools.md) owns transport, messages and result shapes, and [HTTP routes and endpoint behavior](../../shared/routes.md#client-protocols) the routes beside it and their limits.

## Choose what each resource exposes

Add an MCP declaration beside the resource's form, table and actions:

```rust,ignore {title="src/admin/resources/orders.rs"}
use halogen::mcp::McpAccess;

use crate::admin::actions::{MarkAsShipped, MarkSelectedAsShipped};
use crate::models::Order;

fn mcp() -> McpAccess<Self> {
    McpAccess::read()
        .description("Customers' orders. Ship pending or processing orders.")
        .update()
        .action::<MarkAsShipped>()
        .bulk_action::<MarkSelectedAsShipped>()
        .without_fields([Order::notes])
}
```

Reads are the resource default. Writes and actions open individually. A resource that must stay outside client access declares none:

```rust,ignore {title="src/admin/resources/customers.rs"}
use halogen::mcp::McpAccess;

fn mcp() -> McpAccess<Self> {
    McpAccess::none()
}
```

| Declaration | Exposure |
|---|---|
| `read`, `none` | Default reads or no tools |
| `create`, `update`, `delete` | Selected write operations |
| `action::<A>`, `bulk_action::<A>` | Registered typed actions |
| `relation_manager::<M>` | Manager's relationship operations |
| `without_fields` | Typed field exclusions |
| `description` | Resource purpose for the client |
| `action_with::<A>` | Tool description and mapped input |

Naming an action the resource doesn't register fails boot. Credential scopes and policies further restrict everything the declaration opens.

## Keep fields out

Lists use table projections and reads use View projections. Field authorization, secret exclusion and `without_fields` apply to results. Excluded fields also cannot be searched, filtered, sorted or aggregated, because those operations could reveal values indirectly.

## Write through the resource

Tool writes reuse resource handlers, validation, transactions, hooks and write events. Relationship inputs must resolve to allowed keys. Unsupported upload requirements make creation unavailable rather than bypassing validation.

Updates need the version returned by a record read. Stale input writes nothing.

## Confirm destructive runs

Mark an action destructive to have the client ask its user before the tool runs it:

```rust,ignore {title="src/admin/actions/refund_order.rs"}
fn definition(definition: ActionDefinition<Order, ()>) -> ActionDefinition<Order, ()> {
    definition
        .label("Refund")
        .color(Color::Danger)
        .requires_password_confirmation()
        .destructive()
}
```

Deletion and an action that is destructive or [requires confirmation](../actions/confirmation.md) ask the user through the client before execution. The accepted answer binds that user and the exact arguments for five minutes; other arguments ask again. A credential's grant alone never confirms an operation. [MCP tools](../../shared/mcp-tools.md) describes the exchange with the client.

## Follow queued actions

Queued actions expose progress and cancellation to clients supporting MCP tasks. Other clients receive a batch handle and completion through panel notifications. Cancellation skips work not started.

## Scope calls to tenants and parents

Tenant endpoints include the tenant segment and check membership. Nested-resource operations require a parent and authorize it before resolving children. Omitting the parent never requests every parent's records.

## Limit the rate

Configure total and write allowances:

```rust,ignore {title="src/admin/mod.rs"}
use laravel::rate_limit::Limit;

Panel::new(AdminPolicy::view_panel).mcp(
    Mcp::new()
        .rate_limit(Limit::per_minute(120))
        .write_rate_limit(Limit::per_minute(20)),
)
```

Limits apply per credential and user. Write calls consume the smaller allowance as well. Allowed origins are explicit. Traces identify tools and resources without including arguments or record content; write origins reach the activity log.

## Test the exposed tools

Use explicit user scopes in the test client:

```rust,ignore {title="tests/mcp.rs"}
app.halogen()
    .mcp(&staff)
    .scopes([Scope::Read])
    .tool(
        Tool::ListRecords,
        json!({ "resource": "orders", "read": "pending" }),
    )
    .await
    .assert_ok();
```

Check allowed tools, omitted fields, policy denials and version failures. [Test MCP](../testing/mcp.md) gives assertions for confirmations and background tasks.

## See also

- How-to: [Connect clients](../../shared/connect-clients.md)
- How-to: [Connect clients with OAuth](oauth.md)
- How-to: [Confirm before running](../actions/confirmation.md)
- Explanation: [One panel, three interfaces](../concepts/three-doors.md)
