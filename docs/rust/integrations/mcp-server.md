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

Let a warehouse client look up orders and run Shop's shipping actions. The client acts as one panel user, within what the resource opens, what its credential grants and what the user's policies allow. [APIs and AI](index.md) explains how the three meet.

The panel's server runs on `rmcp`. The [local tools for coding agents](../getting-started/coding-agents.md) are a separate server, which works on the application's code. The 1.0 compatibility promise covers both.

## Enable the server

Set up [personal access tokens](access.md) first. In `panel`, register `AccessToken` with the resources for orders, customers, products and categories, and pass `Mcp::new()` to `Panel::mcp`.

::include[../../../rust/examples/shop/docs/integrations/src/mcp_server.rs#integrations/mcp-server/1]{meta='title="src/admin/mod.rs"'}

Clients send Streamable HTTP requests to `POST /admin/mcp`, each with a bearer credential. A browser's session alone authenticates no request. For [OAuth](oauth.md), register its store and use `Mcp::new().oauth()`. A server with no source of credentials fails its boot check:

```text
its MCP server accepts no credential: keep personal access tokens with `.access_tokens::<S>()`, or turn OAuth on with `Mcp::new().oauth()`
```

## Choose what each resource opens

A resource opens its reads by default, so review all four before you give out a credential. `McpAccess::none()` leaves a resource out of discovery and refuses every tool on it.

`fn mcp() -> McpAccess<Self>` goes beside `form` and `table` in the `#[halogen::resource]` implementation, where the macro reads it. A resource over a [record store](../resources/record-stores.md) declares it in its `StoreHooks` the same way.

::include[../../../rust/examples/shop/src/admin/resources/orders.rs#integrations/mcp-server/3]{meta='title="src/admin/resources/orders.rs"'}

`MarkAsShipped` and `MarkSelectedAsShipped` come from `crate::admin::actions`. The declaration opens reads, deletes and both shipping actions, and `without_fields` keeps the order's notes from every client, an admin's included.

| Method | Effect |
|---|---|
| `read()` | Opens discovery, lists, reads and search where the resource has it. |
| `none()` | Starts with every operation closed. |
| `create()`, `update()`, `delete()` | Opens each write on its own. |
| `action::<A>()` | Opens a record action, or an action on the resource as a whole. |
| `bulk_action::<A>()` | Opens an action on a selection. |
| `description(..)` | Tells the client when to use the resource. |
| `without_fields([..])` | Keeps columns from every client, an admin's included. |

The boot check refuses an exposure that names an action, a bulk action or a delete that the resource doesn't run. `Mcp::action::<A>()` on the panel opens a page's header action, which exactly one page must run. A client calls it without `resource` and needs the unrestricted `actions` scope, and the page's and the action's authorization still run.

## Check what the client can read

`describe-resources` lists each resource's operations and input schemas. `list-records` returns the table's values, and `get-record` the View page's projection. A kept-out column also leaves the search, the filters, the sorts, the groups and the summaries. A foreign key takes its relationship along: without `user_id`, no client reads the user's name, or searches, filters, sorts or groups by it.

A closure may read any column, and Halogen can't tell which, so a resource with `without_fields` gives its clients no value that its own code computes. Computed columns and entries leave its results. The `record_title_attribute`'s value takes the place of the title that `record_title` gives, or the route key does when that attribute is kept out too. The global search's titles follow the same rule without their details, and a run's outcomes, queued or not, carry no title. A record's values come as its model serializes them, beside the entries of the relationships that stay.

For a tenant's records, connect to `/admin/{tenant}/mcp` as a member. A nested resource takes its parent's key as `parent`, and Halogen checks access to the parent before it finds the child.

## Write through the resource

Each write opens on its own, and runs the resource's validation, hooks, transaction and [write events](../concepts/writes.md). A relationship takes a key that the user could select. When a required upload rules out creation, the resource's description says so.

An update sends the `version` that `get-record` returned, with the fields that change. A stale version writes nothing and returns the current values, which the client compares before it tries again.

`run-action` takes one key for a record action, keys or a selection for a bulk action, and no key for a resource action. Halogen checks each record, and a versioned action takes each record's version. Downloads, navigation and password prompts stay in the panel.

## Confirm destructive runs

A delete, and an action marked `destructive()` or [requiring confirmation](../actions/confirmation.md), answers its first call with `input_required`. The user reads what will change and ticks a box.

Within five minutes, the client repeats the arguments with the encrypted state and the user's answer. Halogen checks the panel, the tenant, the user, the credential, the tool and the arguments again, and one acceptance covers one run. Declining or cancelling changes nothing.

A client limited to URL elicitation opens the panel's confirmation modal where one exists, and the user finishes there. Without a prompt that the client supports, the server answers `confirmation_unavailable`.

## Follow queued actions

A client that advertises `io.modelcontextprotocol/tasks` gets a task for a [queued action](../actions/queued-actions.md). `tasks/get` reports the share of the jobs that ran and, once the run ends, each record's outcome, to the user who started it. `tasks/cancel` stops the jobs that haven't run. Any other client receives the batch's handle, and the panel's notification gives the user each record's outcome.

## Limit the rate

A credential gets 120 tool calls a minute, 30 of them writes and actions. Halogen counts each credential, and each user across their credentials. This `mcp` function lowers the writes, and `Panel::mcp` takes its result.

::include[../../../rust/examples/shop/docs/integrations/src/mcp_server.rs#integrations/mcp-server/4]{meta='title="src/admin/mod.rs"'}

`Mcp::write_rate_limit` allows 20 writes and actions a minute here, and `Mcp::rate_limit` sets the total. A refused call gives `retryAfter` in seconds. The `halogen.mcp` span names the tool and the resource, without the arguments or the rows, and the activity log names the user and the client.

## See also

- How-to | [Connect an MCP client](../../shared/connect-clients.md)
- Reference | [MCP tools, results and confirmation](../../shared/mcp-tools.md)
- Testing | [Test the MCP server](../testing/mcp.md)
- Explanation | [One panel, three interfaces](../concepts/three-doors.md)
