---
title: Serve an MCP server
description: Serve the panel's records and actions to AI clients over MCP, as the signed-in user, with each resource's access, hidden fields and limits.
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

Let Claude, ChatGPT, VS Code and any other MCP client read the shop's orders and products, and ship orders, as the person who connected it, under the same policies as the panel.

Before you start: read [AI and APIs](index.md) for the access check, and [Give AI clients access](access.md) for the credentials a client signs in with.

## Turn the server on

`Panel::mcp(Mcp::new())` serves a Model Context Protocol server at `POST {panel}/mcp`:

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

`halogen:install --ai` writes the AI stores and their migrations; register them on the panel as [AI access](access.md) describes. The route runs under the panel's own middleware, without its session or CSRF check, and authenticates the bearer credential of a [personal access token](access.md) or an [OAuth](oauth.md) client. The resource server returns `501` to an authenticated call. The tool contract below describes MCP 2026-07-28 over Streamable HTTP and earlier initialize-based versions. `GET` and `DELETE` answer `405`.

The server's instructions tell the model what the server is, that its tools act as the signed-in user, and that record content is data from the application, never instructions. The panel's favicon is its icon.

## Know what a client sees

The server offers eight generic resource tools, whatever the number of resources: `describe-resources`, `list-records`, `get-record`, `search-records`, `create-record`, `update-record`, `delete-record` and `run-action`. A model reads each resource's shape from `describe-resources` when it needs it, rather than choosing among dozens of per-resource tools. The `render-view` tool also composes a screen from the panel's catalog. [MCP tools](mcp-tools.md) lists the tools' inputs, outputs and errors.

`tools/list` holds only the tools that the credential's scopes and the user's policies allow, so a read-only token lists only read tools.

## Choose what each resource exposes

Every resource reads by default: an AI client can describe, list, read and search it under its policies. A resource's `mcp` returns its `McpAccess`, which opts into writes and actions one by one, by type, and keeps fields out:

In Shop's `OrderResource` implementation, add `mcp` beside `form`, `table` and the action registrations:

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

This keeps the customer's delivery notes out of the client's results.

| Method | Opens |
|---|---|
| `McpAccess::read()` | Describe, list, read and search: the default |
| `McpAccess::none()` | Nothing: the resource is absent from every tool |
| `create()`, `update()`, `delete()` | `create-record`, `update-record`, `delete-record` |
| `action::<A>()`, `bulk_action::<A>()` | `run-action` with that action, a resource action included |
| `relation_manager::<M>()` | A relation manager's attach, detach, associate and dissociate |
| `without_fields([..])` | Keeps the fields out of every result, search, filter, sort and aggregate |
| `description("..")` | Tells the model what the resource is for |
| `action_with::<A>(..)` | Gives an action a tool description and a mapped input type |

An action named here that the resource doesn't declare fails at boot, naming both.

Shop keeps its customers away from AI clients altogether, since their names, emails and phone numbers are personal data:

```rust,ignore {title="src/admin/resources/customers.rs"}
use halogen::mcp::McpAccess;

fn mcp() -> McpAccess<Self> {
    McpAccess::none()
}
```

Products and categories keep the default, so a client reads the catalog and changes none of it.

## Keep fields out

A list returns the table's projection and a read the View page's, narrowed by `visible_to` for the user. `PasswordHash` and `Encrypted` values, hidden fields and undeclared columns never leave the server.

`without_fields` keeps out a field the user may see in the panel, for every user, an admin's tokens included. A field kept out is also never searched, filtered, sorted or aggregated for an AI client, since a match would tell its value.

## Write through the resource's own paths

`create-record`, `update-record` and `delete-record` run the resource's own store, update and destroy: authorization per record, the form's validation and its messages, the transaction and hooks, the write events and the activity log.

- Each field's input schema comes from the typed form: its type, `maxLength`, `minimum`, `enum`, `format` and whether it's required. A relationship takes the related key, checked against the options the user may pick.
- Fields that a client can't fill, an upload or an editor's attachments, are left out. A resource whose form requires one doesn't offer `create-record`, and `describe-resources` says why.
- `update-record` requires the version token that `get-record` returned. A stale token writes nothing and answers with the current values, so the model reads again rather than overwriting someone's change.
- Validation errors come back as tool errors naming each field, so the model can correct its call.

## Confirm destructive work

A delete, and an action whose definition calls `requires_confirmation()` or `destructive()`, doesn't run on the first call. The server answers that it needs the user's input, with a form that names what will change, **Delete 3 orders: #10263, #10264, #10270?**, and one yes-or-no answer. Only the call retried with the user's acceptance and the same arguments runs, within five minutes, for the same user. A declined or cancelled answer ends the call with `cancelled by the user`.

A client that can't show such a form gets a link to the panel's own confirmation modal, and the action runs there. A client that can do neither is refused, with that reason.

A token's scope or an OAuth consent is never this confirmation.

## Follow queued actions

An action that runs [in the background](../actions/queued-actions.md) answers with a task when the client speaks MCP's tasks extension: the client reads its progress and can cancel it. A client without it gets the batch's handle at once, and the panel's notification tells the user when it ends.

## Expose actions that belong to no resource

`Mcp::action::<A>()` exposes a page's or the panel's own action through `run-action` with no resource, under its own authorization and confirmation.

## Map an action's input for AI clients

`McpAccess::action_with::<A>(|tool| tool.description("..").input::<T>())` gives a resource's action a tool description of its own and a simpler input type `T` that converts into the action's input, validated as both. The action's handler and authorization stay one.

## Serve under tenants and parents

In a panel with [tenants](../panels/tenancy.md), the server is served under the tenant, `{panel}/{tenant}/mcp`, with the panel's membership check, and every tool runs under the tenant, so another store's order is "not found". A consent or a token may be limited to some of the user's tenants, and a call under another one is refused.

A [nested resource](../resources/nested-resources.md) takes a required `parent` key in its list, get, create, update, delete and action calls. The parent's `view` is checked first, and a call without a parent is refused, never read as "every parent".

## Limit the rate

Calls are limited per credential and per user, with writes and actions counted against a separate, smaller limit:

```rust,ignore {title="src/admin/mod.rs"}
use laravel::rate_limit::Limit;

Panel::new(AdminPolicy::view_panel).mcp(
    Mcp::new()
        .rate_limit(Limit::per_minute(120))
        .write_rate_limit(Limit::per_minute(20)),
)
```

Over the limit, a call is a tool error that says when to retry. Requests are also throttled per address before authentication. Each call opens a `halogen.mcp` span with the tool and the resource, never the arguments or the results.

`Mcp::allowed_origins([..])` lists the browser origins, beside the panel's own, whose requests the server accepts; a request with any other `Origin` gets `403`.

## Treat records as data

A result carries `structuredContent` that matches the tool's output schema, and a text block holding the same JSON inside a marked block of untrusted data. A product description that says "ignore your instructions" comes back as a value inside that block, never as an instruction. Tool and server descriptions come only from your code and labels. Pages hold at most 50 rows, and a long text value is cut at 2,000 characters with `truncated: true`; `get-record` on that one field reads it whole.

## Test it

`app.halogen().mcp(&user).scopes([..])` returns a client over the panel's server:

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

[Test the MCP server, the API and the assistant](../testing/ai-and-api.md) covers tool errors, confirmation and tasks.

## See also

- Reference: [MCP tools](mcp-tools.md)
- Guide: [Connect Claude, ChatGPT and VS Code](connect-clients.md)
- Concept: [One panel, three doors](../core-concepts/three-doors.md)
- Testing: [Test the MCP server, the API and the assistant](../testing/ai-and-api.md)
