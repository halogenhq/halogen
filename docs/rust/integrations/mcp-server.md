---
title: Serve an MCP server
description: Give MCP clients access to selected records and actions, protect private fields and require confirmation before destructive operations.
type: how-to
related:
  - integrations/access
  - shared/mcp-tools
  - shared/connect-clients
  - testing/mcp
prerequisites:
  - integrations
---

Give a warehouse assistant permission to look up orders and mark them as shipped. The assistant acts as a panel user. The user's policies, the credential's grant and the resource's MCP declaration must all allow the operation.

The panel uses [rmcp](https://github.com/modelcontextprotocol/rust-sdk), the official Rust SDK. The 1.0 compatibility promise covers both the panel server and the [local tools for coding agents](../getting-started/coding-agents.md). Only the panel server works with records.

## Enable the server

Set up [personal access tokens](access.md) and their storage first. In Shop's panel, register the token model and enable `Panel::mcp` alongside the resources.

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen::ai::Mcp;
use halogen_react::React;

use crate::admin::resources::{
    CategoryResource, CustomerResource, OrderResource, ProductResource,
};
use crate::models::{AccessToken, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .access_tokens::<AccessToken>()
        .resource::<OrderResource>()
        .resource::<CustomerResource>()
        .resource::<ProductResource>()
        .resource::<CategoryResource>()
        .mcp(Mcp::new())
}
# fn main() {}
```

The panel accepts Streamable HTTP at `POST /admin/mcp`. Each request needs a bearer token. A browser session alone gives no access. To accept [OAuth](oauth.md), register the OAuth store and call `Mcp::new().oauth()`. The panel refuses to boot without a credential source.

```text
its MCP server accepts no credential: keep personal access tokens with `.access_tokens::<S>()`, or turn OAuth on with `Mcp::new().oauth()`
```

## Choose what each resource opens

Resources allow reads by default. Before issuing credentials, review every registered resource. Return `McpAccess::none()` from `fn mcp` to leave a resource out of discovery and all tool calls.

In the resource's implementation, add `fn mcp` beside `form` and `table`. This example opens the two shipping actions and keeps internal notes private.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::mcp::McpAccess;

use crate::admin::actions::{MarkAsShipped, MarkSelectedAsShipped};
use crate::models::Order;

# type Orders = crate::admin::resources::OrderResource;
# trait Access: Sized {
#     fn mcp() -> McpAccess<Self>;
# }
# impl Access for Orders {
fn mcp() -> McpAccess<Self> {
    McpAccess::read()
        .description("Orders awaiting shipment or already with the carrier.")
        .action::<MarkAsShipped>()
        .bulk_action::<MarkSelectedAsShipped>()
        .without_fields([Order::notes])
}
# }
# fn main() {}
```

| Method | Effect |
|---|---|
| `read()` | Allow discovery, listing, reading and search where available. |
| `none()` | Start with every operation closed. |
| `create()`, `update()`, `delete()` | Open each write independently. |
| `action::<A>()` | Allow a record action or an action on the resource as a whole. |
| `bulk_action::<A>()` | Allow an action on a selection. |
| `description(..)` | Tell the client when to use the resource. |
| `without_fields([..])` | Exclude columns even for administrators. |

The panel checks at boot that the resource runs each named action. For a page header action, use `Mcp::action::<A>()` on the panel. Exactly one page must supply it. The client omits `resource` and needs `actions` across all resources. The page and action still check the user.

## Check what the client can read

Use `describe-resources` to inspect the available operations and their input schemas. `list-records` returns the table's projection. `get-record` returns the View page's projection. Excluded columns also stay out of search, filters, sorts, grouping and summaries.

For tenant-owned records, connect to `/admin/{tenant}/mcp`. The user must belong to that tenant. For a nested resource, pass the parent record's key as `parent`. The panel checks the parent's policy before looking up the child.

## Write through the resource

Open only the writes the client needs. The resource runs its usual validation, hooks, transaction and [write events](../concepts/writes.md). A relationship takes a key the user can select. If creation needs an upload, the description explains why the client can't create that record.

For an update, send the `version` from `get-record` with the changed fields. A stale version leaves the record untouched. Review the returned values before retrying.

For `run-action`, pass one key for a record action, keys or a selection for a bulk action, and no keys for a resource action. The panel checks each selected record. Supply the versions of individual records when the action requires them. File downloads, page navigation and password prompts belong in the panel.

## Confirm destructive runs

The server requests confirmation for deletes and for actions marked `destructive()` or configured to [require confirmation](../actions/confirmation.md). The first call returns `input_required`. A form names the change and asks the user to tick a box.

The client has five minutes to repeat the call with the same arguments, the encrypted state and the user's answer. Halogen checks the panel, tenant, user, credential, tool and arguments again. Acceptance can authorize one run. Declining or cancelling leaves the records unchanged.

A client that supports only URL elicitation can open the panel's confirmation modal when one exists. The user completes the operation there. Without a supported way to ask, the server returns `confirmation_unavailable`.

## Follow queued actions

A client that declares `io.modelcontextprotocol/tasks` can poll a [queued action](../actions/queued-actions.md) with `tasks/get` and cancel pending work with `tasks/cancel`. Other clients receive the batch handle. The panel notification reports each record's outcome.

## Limit the rate

Each credential and each user across credentials can make 120 tool calls a minute by default. Writes and actions also count against a separate limit of 30 a minute. To lower that limit, pass these settings to `Panel::mcp`.

```rust,standalone_crate {title="src/admin/mod.rs"}
use halogen::ai::Mcp;
use laravel::rate_limit::Limit;

let settings = Mcp::new().write_rate_limit(Limit::per_minute(20));
```

Use `Mcp::rate_limit` to change the overall limit. A refusal includes `retryAfter` in seconds. The `halogen.mcp` span names the tool and resource without logging arguments or records. The activity log attributes writes to the user and names the client.

## See also

- How-to | [Connect an MCP client](../../shared/connect-clients.md)
- Reference | [MCP tools, results and confirmation](../../shared/mcp-tools.md)
- Testing | [Test the MCP server](../testing/mcp.md)
- Explanation | [One panel, three interfaces](../concepts/three-doors.md)
