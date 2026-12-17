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

Shop's warehouse staff ask an AI client to look up orders and to mark them shipped. The client acts as one of the panel's users. It does what the resource opens, the credential grants and the user's policies allow, as [APIs and AI](index.md) explains.

This server runs on `rmcp` and works on the panel's records. The [local tools for coding agents](../getting-started/coding-agents.md) are another server, for the application's code. The 1.0 compatibility promise covers both.

## Enable the server

Clients need credentials, so set up [personal access tokens](access.md) first. This `panel` function registers `AccessToken` and the resources of the orders, the customers, the products and the categories, and passes `Mcp::new()` to `Panel::mcp`.

::include[../../../rust/examples/shop/docs/integrations/src/mcp_server.rs#integrations/mcp-server/1]{meta='title="src/admin/mod.rs"'}

The server answers Streamable HTTP at `POST /admin/mcp`. Each request carries a bearer credential, and a browser's session authenticates none. With [OAuth](oauth.md), `Panel::oauth` and a store of its own, clients ask the user for access instead. Without any source of credentials, the panel fails its boot check:

```text
its MCP server accepts no credential: keep personal access tokens with `.access_tokens::<S>()`, or let clients ask for access with `.oauth::<S>()`
```

## Choose what each resource opens

A resource opens its reads to AI clients unless its `fn ai` says otherwise, so review all four before you hand out a credential. `AiAccess::none()` keeps a resource out of discovery and refuses every tool on it.

Declare `fn ai() -> AiAccess<Self>` beside `form` and `table` in the `#[halogen::resource]` implementation. A resource over a [record store](../resources/record-stores.md) declares it in its `StoreHooks`.

::include[../../../rust/examples/shop/src/admin/resources/orders.rs#integrations/mcp-server/3]{meta='title="src/admin/resources/orders.rs"'}

Clients read the orders, delete them and run both shipping actions of `crate::admin::actions`. `without_fields` keeps the order's notes from all of them, an admin's included.

| Method | Effect |
|---|---|
| `read()` | Opens discovery, lists, reads and search where the resource has it. |
| `none()` | Starts with every operation closed. |
| `create()`, `update()`, `delete()` | Opens each write on its own. |
| `action::<A>()` | Opens a record action, or an action on the resource as a whole. |
| `bulk_action::<A>()` | Opens an action on a selection. |
| `description(..)` | Tells the client when to use the resource. |
| `without_fields([..])` | Keeps columns from every client, an admin's included. |

The boot check refuses an access that opens an action, a bulk action or a delete that the resource doesn't run.

`Mcp::action::<A>()` on the panel opens an action that belongs to no resource: one page's header action, or a [`PanelAction`](../actions/placing-actions.md) that `Panel::action::<A>()` adds. A client runs it without `resource`, under an `actions` scope over every resource. The action's own `authorize` decides, after the page's for a header action.

## Check what the client can read

`describe-resources` lists what each resource opens, with the schemas of its inputs. `list-records` returns the table's values and `get-record` the View page's. The policy alone decides which records a client reads, also where `without_view_page` leaves the page out.

`without_fields` takes a column out of the results, the search, the filters, the sorts, the groups and the summaries, and closes the ways around it:

- A foreign key takes its relationship along. Without `user_id`, no client reads that user's name, or searches, filters, sorts or groups by it.
- A closure may read any column, so computed columns and entries leave the results. A record's values come as its model serializes them, beside the entries of the relationships that stay.
- The value of `record_title_attribute` stands in for the title that `record_title` computes, or the route key where that attribute is kept out too. The global search titles its matches the same way, without details.
- A run's outcomes carry no title, queued or not.

In a panel with tenants, a member connects to `/admin/{tenant}/mcp`, whose metadata names that URL. An OAuth token for `/admin/mcp` works there within the tenants that its grant reaches, and one for a tenant's URL works at that URL alone. A nested resource takes its parent's key as `parent`, and the server checks access to the parent before it looks for the child.

## Write through the resource

A write that you open runs the resource's validation, hooks, transaction and [write events](../concepts/writes.md). A relationship takes the key of a record that the user could select. Where a required upload rules out creation, the resource's description says so.

`update-record` sends the fields that change, with the `version` from `get-record`. On a stale version it writes nothing and returns the current values, for the client to compare before it tries again.

`run-action` takes one key for a record action, keys or a selection for a bulk action, and no key for an action on the resource as a whole. The policy decides on each record, and a versioned action takes each one's version. Downloads, navigation and password prompts stay in the panel.

## Confirm destructive runs

A delete, an action marked `destructive()` and one that [requires confirmation](../actions/confirmation.md) answer their first call with `input_required`. The client shows its user what will change, with a box to tick.

It then repeats the call within five minutes, with the encrypted state and the user's answer. The server checks the panel, the tenant, the user, the credential, the tool and the arguments again. One acceptance covers one run, and declining or cancelling changes nothing.

A client that supports URL elicitation alone gets a [link](../../shared/query.md#links-to-actions) to the page of the panel that shows the action, and its user confirms there. A link holds up to 100 records. Where no page can ask, as for an action that the panel adds itself or a panel `without_ui`, and for a client that supports neither, the call answers `confirmation_unavailable`.

## Follow queued actions

A [queued action](../actions/queued-actions.md) becomes a task for a client that advertises `io.modelcontextprotocol/tasks`. `tasks/get` gives the user who started it the share of the jobs that ran and, at the end, each record's outcome. `tasks/cancel` stops the jobs that haven't run. Another client gets the batch's handle, and the panel notifies the user of each record's outcome.

## Limit the rate

A user makes 120 tool calls a minute across their tokens and clients, of which 30 may write or run an action. Each user of a shared OAuth client has limits of their own. This `mcp` function lowers the second, and `Panel::mcp` takes what it returns.

::include[../../../rust/examples/shop/docs/integrations/src/mcp_server.rs#integrations/mcp-server/4]{meta='title="src/admin/mod.rs"'}

`Mcp::write_rate_limit` leaves 20 writes and actions a minute, and `Mcp::rate_limit` would change the total. A call over a limit gets `retryAfter` in seconds.

The `halogen.mcp` span names each call's tool and resource, and neither its arguments nor its rows. The activity log names the user and the client.

## See also

- How-to | [Connect an MCP client](../../shared/connect-clients.md)
- Reference | [MCP tools, results and confirmation](../../shared/mcp-tools.md)
- Testing | [Test the MCP server](../testing/mcp.md)
- Explanation | [One panel, three interfaces](../concepts/three-doors.md)
