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

Let a warehouse client look up orders and run Shop's shipping actions. It acts as a panel user within the [access granted](index.md) by the resource, credential and user policy.

The panel server uses `rmcp` to serve records. The [local tools for coding agents](../getting-started/coding-agents.md) work on application code. The 1.0 compatibility promise covers both servers.

## Enable the server

Set up [personal access tokens](access.md) first. In `panel`, register `AccessToken` and the resources for orders, customers, products and categories. Pass `Mcp::new()` to `Panel::mcp`.

::include[../../../rust/examples/shop/src/docs/integrations/mcp_server.rs#integrations/mcp-server/1]{meta='title="src/admin/mod.rs"'}

Clients send Streamable HTTP requests to `POST /admin/mcp`. Each request requires a bearer token. A browser session alone won't authenticate it. For [OAuth](oauth.md), register its store and use `Mcp::new().oauth()`. The boot check requires a credential source.

```text
its MCP server accepts no credential: keep personal access tokens with `.access_tokens::<S>()`, or turn OAuth on with `Mcp::new().oauth()`
```

## Choose what each resource opens

Resources allow reads by default. Review all four resources before issuing credentials. Return `McpAccess::none()` to exclude one from discovery and tool calls.

Put the `fn mcp() -> McpAccess<Self>` method beside `form` and `table` in the `#[halogen::resource]` implementation, where the macro reads it.

::include[../../../rust/examples/shop/src/admin/resources/orders.rs#integrations/mcp-server/3]{meta='title="src/admin/resources/orders.rs"'}

Import both actions from `crate::admin::actions`. The declaration opens reads, deletes, and the individual and bulk shipping actions. `without_fields` keeps order notes private even for admins.

| Method | Effect |
|---|---|
| `read()` | Allow discovery, listing, reading and search where available. |
| `none()` | Start with every operation closed. |
| `create()`, `update()`, `delete()` | Open each write independently. |
| `action::<A>()` | Allow a record action or an action on the resource as a whole. |
| `bulk_action::<A>()` | Allow an action on a selection. |
| `description(..)` | Tell the client when to use the resource. |
| `without_fields([..])` | Exclude columns even for administrators. |

At boot Halogen checks that the resource runs every named action. To expose a page header action, call `Mcp::action::<A>()` on the panel. Exactly one page must provide it. The client omits `resource` and needs the unrestricted `actions` scope. Page and action authorization still run.

## Check what the client can read

Call `describe-resources` to inspect operations and input schemas. `list-records` returns table values and `get-record` returns the View projection. Excluded columns also stay out of searches, filters, sorting, grouping and summaries.

For tenant records, connect to `/admin/{tenant}/mcp` as a member. For a nested resource, supply the parent's key as `parent`. Halogen checks access to the parent before finding the child.

## Write through the resource

Enable each required write explicitly. It runs the resource's validation, hooks, transaction and [write events](../concepts/writes.md). A relationship needs a selectable key. If a required upload prevents creation, the resource description explains the restriction.

For an update, send the `version` from `get-record` with the changed fields. A stale version prevents the write. Compare the returned values before retrying.

For `run-action`, send one key for a record action, keys or a selection for a bulk action, or no keys for a resource action. Halogen checks each record. Supply individual versions when required. Use the panel for downloads, navigation and password prompts.

## Confirm destructive runs

Deletes and actions marked `destructive()` or [requiring confirmation](../actions/confirmation.md) return `input_required` on the first call. The user reviews the change and checks a box.

Within five minutes, repeat the arguments with the encrypted state and the answer. Halogen rechecks the panel, tenant, user, credential, tool and arguments. Acceptance covers one run. Declining or cancelling changes nothing.

A client limited to URL elicitation can open a panel confirmation modal when available. The user finishes there. Without a supported prompt, the server returns `confirmation_unavailable`.

## Follow queued actions

Clients advertising `io.modelcontextprotocol/tasks` can poll a [queued action](../actions/queued-actions.md) with `tasks/get` and cancel pending work with `tasks/cancel`. Other clients receive the batch handle. The panel notification lists outcomes per record.

## Limit the rate

The default budget is 120 tool calls per minute, including up to 30 writes and actions. Halogen counts each credential and each user across credentials. To lower the write limit, pass the result of this `mcp` function to `Panel::mcp`.

::include[../../../rust/examples/shop/src/docs/integrations/mcp_server.rs#integrations/mcp-server/4]{meta='title="src/admin/mod.rs"'}

`Mcp::write_rate_limit` sets 20 writes or actions per minute here. `Mcp::rate_limit` controls the total. A refusal gives `retryAfter` in seconds. The `halogen.mcp` span names the tool and resource without recording arguments or rows. The activity log identifies the user and client.

## See also

- How-to | [Connect an MCP client](../../shared/connect-clients.md)
- Reference | [MCP tools, results and confirmation](../../shared/mcp-tools.md)
- Testing | [Test the MCP server](../testing/mcp.md)
- Explanation | [One panel, three interfaces](../concepts/three-doors.md)
