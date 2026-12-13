---
title: Serve an MCP server
description: Open a panel's records and actions to AI clients through MCP, with field exclusions, the user's confirmation, tasks, tenant boundaries and rate limits.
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

Open the shop's orders to Claude, ChatGPT and other MCP clients, which read them and ship them as the signed-in user, under that user's policies. Register [credential storage](access.md) and read [the interface boundaries](index.md) before you open any write.

The MCP server is experimental: it runs on the rmcp SDK, outside 1.0's compatibility promise, and its API may change in a minor release.

## Enable the server

Turn the server on in the panel:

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

`Panel::mcp` serves `POST {panel}/mcp` on the panel's own middleware stack, without its session or CSRF check, beside OAuth's well-known metadata. A panel with tenants serves the same server under each tenant too, at `{panel}/{tenant}/mcp`. Each request carries a bearer credential, a personal access token or an OAuth token, that names the user the client acts as. The server is a door beside the browser's pages and the [HTTP API](http-api.md) into the same handlers, so a resource opens to AI clients only what its declaration below opens. [MCP tools](../../shared/mcp-tools.md) describes the transport, the tools and their results.

## Choose what each resource opens

Declare a resource's MCP access beside its form, table and actions:

```rust,ignore {title="src/admin/resources/orders.rs"}
use halogen::mcp::McpAccess;

use crate::admin::actions::{MarkAsShipped, MarkSelectedAsShipped};
use crate::models::Order;

fn mcp() -> McpAccess<Self> {
    McpAccess::read()
        .description("Customers' orders. Ship the paid ones that wait in the warehouse.")
        .update()
        .action::<MarkAsShipped>()
        .bulk_action::<MarkSelectedAsShipped>()
        .without_fields([Order::notes])
}
```

A resource that declares nothing opens its reads. A resource whose records stay out of every AI client opens nothing:

```rust,ignore {title="src/admin/resources/customers.rs"}
use halogen::mcp::McpAccess;

fn mcp() -> McpAccess<Self> {
    McpAccess::none()
}
```

| Declaration | Opens |
|---|---|
| `read()`, `none()` | The reads, or nothing at all |
| `create()`, `update()`, `delete()` | Each write on its own |
| `action::<A>()`, `bulk_action::<A>()` | A record or resource action, and a bulk action, by their types |
| `relation_manager::<M>()` | The attach, detach, associate and dissociate runs of a relation manager |
| `action_with::<A>(..)` | An action with its own description and an input type of the client's |
| `without_fields([..])` | Nothing of these columns, in any answer |
| `description(..)` | What the resource is for, which tells the model when to reach for it |

An action or a relation manager that the resource doesn't run fails the panel's boot, naming both. The credential's scopes and the user's policies narrow whatever the declaration opens, and never widen it.

## Open a page's actions

An action of a page's header, such as a settings page's, belongs to no resource. Open it on the panel's `Mcp`:

```rust,ignore {title="src/admin/mod.rs"}
use halogen::ai::Mcp;

use crate::admin::pages::RebuildSearchIndex;

Panel::new(AdminPolicy::view_panel).mcp(Mcp::new().action::<RebuildSearchIndex>())
```

A client runs it through `run-action` with no resource, under the page's access check and the action's own `authorize`, with a credential that grants `actions` over every resource. The panel fails to boot when no page runs the action, or when several do.

## Keep fields out

Lists answer the table's projection and reads the View page's. Field authorization and `without_fields` apply to every answer, whoever asks, an admin included. A field kept out is never searched, filtered, sorted, grouped or summed for a client either, since a match would tell its value.

## Write through the resource

`create-record`, `update-record` and `delete-record` run the resource's own create, update and delete, with its policy, validation, transaction, hooks, write events and activity log. A relationship takes the key of a record the user may choose. A form that requires an upload offers no `create-record`, and `describe-resources` says why.

An update sends the version that `get-record` read. When someone saved the record since, it writes nothing and answers the record's current values.

## Run actions

`run-action` runs an action of a resource as the panel runs it. A record action takes one key, a bulk action takes keys or a selection, and an action of the resource as a whole takes none. A selection is every record that a tab, a search and filters of the list match, but those it excepts, under the table's `max_selectable_records`, or 100,000 records for a queued action. An action that requires versions takes each record's version from `get-record`, and a record that changed since runs nothing.

The answer holds the action's outcome on each record, with the reason of any it skipped, and the action's data from `ActionResult::data`, never the toast's words. An action that answers with a file or opens a page, and one that asks for the user's password, runs in the panel alone, and the tool says so.

## Confirm destructive runs

Mark an action destructive, and a client asks its user before the tool runs it:

```rust,ignore {title="src/admin/actions/refund_order.rs"}
fn definition(definition: ActionDefinition<Order, ()>) -> ActionDefinition<Order, ()> {
    definition
        .label("Refund")
        .color(Color::Danger)
        .destructive()
}
```

`delete-record` and every action that is destructive or [requires confirmation](../actions/confirmation.md) answer the first call with MCP's `input_required`: a form that names what changes, such as "Refund “#10263”?", and one box to tick. The call's state is encrypted with the application's key and bound to the panel, the tenant, the user, the credential, the tool and its arguments, for five minutes. The client calls the tool again with the user's answer, and an accepted answer runs the call once, after every check of the run runs again. A declined or cancelled answer runs nothing.

A client that opens links but shows no form gets the link to the panel's own modal of the action on its row, where the user confirms and runs it. A client that does neither, or that speaks a protocol version older than MCP 2026-07-28, is refused with the reason. A credential's consent or scope never stands for a confirmation.

## Follow queued actions

A [queued action](../actions/queued-actions.md) answers a task to a client that declares MCP's `io.modelcontextprotocol/tasks` extension: `tasks/get` reports how far its batch has gone, and `tasks/cancel` cancels the jobs that haven't started. Another client gets the batch's handle at once. Either way, the user's notification in the panel tells how the run ended, record by record.

## Scope calls to tenants and parents

Under `{panel}/{tenant}/mcp`, the tenant must be one of the user's, and every tool reaches that tenant's records alone. A nested resource's tools take its parent record's key as `parent`: the parent's own policy runs first, a record under another parent isn't found, and a call without one is refused, never read as every parent's.

## Limit the rate

Set the calls a minute that each credential and each user make, and those that write:

```rust,ignore {title="src/admin/mod.rs"}
use laravel::rate_limit::Limit;

Panel::new(AdminPolicy::view_panel).mcp(
    Mcp::new()
        .rate_limit(Limit::per_minute(120))
        .write_rate_limit(Limit::per_minute(20)),
)
```

A write or an action counts against both. A call over a limit is a tool error that says when to try again. Each call runs in a `halogen.mcp` span that names the tool and the resource, never the arguments or the records, and its writes reach the activity log as the user's, through the client.

## Test the server

Call the tools as a user in a test:

```rust,ignore {title="tests/mcp.rs"}
let client = app.halogen().mcp(&staff).scopes([Scope::Read, Scope::Actions]);
let asked = client
    .tool(
        Tool::RunAction,
        json!({ "resource": "orders", "action": "refund-order", "keys": [order.id] }),
    )
    .await;
asked.assert_input_required();
client.accept(&asked).await.assert_ok();
```

[Test the MCP server](../testing/mcp.md) covers the client, its assertions, confirmations and tasks.

## See also

- How-to: [Connect an MCP client](../../shared/connect-clients.md)
- How-to: [Connect clients with OAuth](oauth.md)
- Reference: [MCP tools, results and confirmation](../../shared/mcp-tools.md)
- How-to: [Confirm before running](../actions/confirmation.md)
- Explanation: [One panel, three interfaces](../concepts/three-doors.md)
