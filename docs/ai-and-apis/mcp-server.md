---
title: Serve an MCP server
description: Expose resource reads and selected writes through MCP, with field exclusions, confirmation, tenant boundaries and rate limits.
type: how-to
related:
  - ai-and-apis/mcp-tools
  - ai-and-apis/access
  - ai-and-apis/connect-clients
  - testing/ai-and-api
prerequisites:
  - ai-and-apis
roadmap: [P55]
---

Expose Shop's records and selected actions to AI clients through MCP, under the connected user's policies.

Before you start: [AI and APIs](index.md) explains access, and [Give AI clients access](access.md) covers bearer credentials.

## Enable the server

Register the resources and call `Panel::mcp(Mcp::new())`:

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

The endpoint is `POST {panel}/mcp`. Its middleware authenticates a personal access token or an [OAuth](oauth.md) token without the panel session or CSRF check. Generate the stores and migrations with `halogen:install --ai`, then register them on the panel. The protected-resource handler authenticates requests and returns `501` for an authenticated call.

The MCP tool interface uses Streamable HTTP, with MCP 2026-07-28 and the SDK's initialize-based versions. `GET` and `DELETE` receive `405`. [MCP tools](mcp-tools.md) describes the transport, inputs and results.

## Choose what each resource exposes

In the `OrderResource` implementation, add `mcp` alongside `form`, `table` and its action registrations:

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

This declaration permits reads, updates and the two shipping actions, while excluding delivery notes. Exposure is an upper bound: credential scopes and policies still apply.

| Method | Effect |
|---|---|
| `McpAccess::read()` | Permits describe, list, read and search; the default |
| `McpAccess::none()` | Hides the resource from every tool |
| `create()`, `update()`, `delete()` | Opens the corresponding write tool |
| `action::<A>()`, `bulk_action::<A>()` | Opens the named record, resource or bulk action |
| `relation_manager::<M>()` | Opens the manager's attach, detach, associate and dissociate operations |
| `without_fields([..])` | Excludes typed fields from results and query operations |
| `description("..")` | Describes the resource to the model |
| `action_with::<A>(..)` | Supplies a tool description and mapped input type for an action |

An exposed action must also be declared on the resource. Otherwise, boot fails with the resource and action names.

To keep customer data out of AI clients, use this declaration on `CustomerResource`:

```rust,ignore {title="src/admin/resources/customers.rs"}
use halogen::mcp::McpAccess;

fn mcp() -> McpAccess<Self> {
    McpAccess::none()
}
```

Products and categories can retain the read default. The server offers only tools allowed by the credential's scopes and user policies. `describe-resources` supplies the reachable resources' fields, filters and actions; generic tools use that description instead of a separate tool for every resource.

## Keep fields out

List results use the table's projection; record reads use the View page's projection. Both respect `visible_for`. Password hashes, encrypted values, hidden fields and undeclared columns stay on the server.

Use `without_fields` for fields that panel users may see but AI clients must not receive. It applies even to admin credentials. Excluded fields cannot be searched, filtered, sorted or aggregated through MCP, because those operations could reveal their values.

Tool results contain `structuredContent` and matching JSON text marked as untrusted application data. Descriptions come from your code and labels. Lists contain at most 50 rows; text longer than 2,000 characters is truncated with `truncated: true`. A targeted `get-record` read retrieves one field whole.

## Write through the resource

Create, update and delete tools use the resource's `store`, `update` and `destroy` paths. These run per-record authorization, form validation, transactions, hooks, write events and the activity log.

The typed form supplies each input's JSON Schema. Relationships accept a related key checked against the user's allowed options. Uploads and editor attachments are excluded; if the form requires one, `create-record` is unavailable and the description explains why.

Updates require the version from `get-record`. A stale version writes nothing and returns the visible current values as a tool error. Validation failures name the fields the model must correct.

## Confirm destructive work

Deletes and actions marked `requires_confirmation()` or `destructive()` first request the user's answer. The prompt names the affected records and change. Only acceptance retried with the same arguments, by the same user, within five minutes permits execution. Declining or cancelling returns `cancelled by the user`.

Clients without form elicitation receive a link to the panel's confirmation modal, where the action runs. Clients supporting neither mechanism are refused. A token grant or OAuth consent does not satisfy this per-operation confirmation.

## Follow queued actions

A [queued action](../actions/queued-actions.md) returns an MCP task when the client supports `io.modelcontextprotocol/tasks`. The client can inspect progress with `tasks/get` and cancel with `tasks/cancel`. Other clients receive a batch handle immediately; the panel notification reports completion.

## Scope calls to tenants and parents

A panel with [tenants](../panels/tenancy.md) serves `{panel}/{tenant}/mcp` and checks membership. Every query carries that tenant condition, so another tenant's record is not found. A credential restricted to selected tenants is refused under another tenant.

A [nested resource](../resources/nested-resources.md) requires `parent` for list, get, create, update, delete and action calls. The server checks the parent's `view` ability first. Omitting it is an error; it never means all parents.

## Limit the rate

Configure total and write limits independently:

```rust,ignore {title="src/admin/mod.rs"}
use laravel::rate_limit::Limit;

Panel::new(AdminPolicy::view_panel).mcp(
    Mcp::new()
        .rate_limit(Limit::per_minute(120))
        .write_rate_limit(Limit::per_minute(20)),
)
```

Limits apply per credential and user. Writes and actions also consume the smaller write allowance. Calls over the limit return a tool error with retry timing; requests are throttled per address before authentication.

`Mcp::allowed_origins([..])` adds browser origins to the panel's own. Other `Origin` values receive `403`. Each call opens a `halogen.mcp` span containing the tool and resource, without arguments or results. Write origins identify the caller in the activity log, and policy denials dispatch `AuthorizationDenied`.

## Test the exposed tools

Use the MCP test client with a user and explicit scopes:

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

The client supports assertions on tool results, errors, confirmation and tasks.

## See also

- Reference: [MCP tools](mcp-tools.md)
- Guide: [Connect Claude, ChatGPT and VS Code](connect-clients.md)
- Concept: [One panel, three doors](../core-concepts/three-doors.md)
- Testing: [Test the MCP server, the API and the assistant](../testing/ai-and-api.md)
