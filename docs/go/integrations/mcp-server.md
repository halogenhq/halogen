---
title: Serve an MCP server
description: Open chosen records and actions of a Go panel to AI clients over MCP, keep private fields back and confirm destructive runs.
type: how-to
related:
  - integrations/access
  - shared/mcp-tools
  - shared/connect-clients
  - testing/mcp
prerequisites:
  - integrations
---

Shop's warehouse staff ask an AI client to look up orders and to mark them shipped. The client acts as one of the panel's users. A call runs when the resource opens the operation, the credential grants it and the user's policy allows it.

The server runs on the official [Go SDK](https://github.com/modelcontextprotocol/go-sdk) and works on the panel's records. The [local tools for coding agents](../getting-started/coding-agents.md) are another server, for the application's code. The 1.0 compatibility promise covers both.

## Enable the server

Clients need credentials, so set up [personal access tokens](access.md) first. Then pass `mcp.New()` to `MCP`, beside the token store and the resources:

::include[../../../go/examples/shop/docs/integrations/mcp-server/admin/panel.go#integrations/mcp-server/1]{meta='title="admin/panel.go"'}

The server answers Streamable HTTP at `POST /admin/mcp`, outside the panel's session, CSRF and Inertia middleware. Each request carries a bearer credential, and a browser's session authenticates none. With [`OAuth`](oauth.md), a client asks its user for access in place of a token. Without any source of credentials, `Register` returns an error:

```text
halogen: the admin panel: its MCP server accepts no credential: keep personal access tokens with AccessTokens(ai.NewAccessTokens("halogen_access_tokens")), or let clients ask for access with OAuth(ai.NewOAuthServer("halogen_oauth"))
```

A client in a browser sends an `Origin`, and any but the panel's own gets a `403`. `mcp.New().AllowedOrigins("https://claude.ai")` admits another.

## Choose what each resource opens

A resource opens its reads to AI clients unless its `AI` says otherwise, so review each one before you hand out a credential. `ai.NewAccess()` opens nothing: it keeps a resource out of discovery and refuses every tool on it.

A resource declares its access with `AI`, beside `Form` and `Table`, and one over a [record store](../resources/record-stores.md) has the same setter. These are the orders:

::include[../../../go/examples/shop/docs/integrations/mcp-server/admin/orders.go#integrations/mcp-server/3]{meta='title="admin/orders.go"'}

Clients read the orders, delete them and run both shipping actions. `WithoutFields(&o.Notes)` keeps the orders' notes from every client, an admin's included.

| Setter | Effect |
|---|---|
| `ai.NewReadAccess()` | Opens discovery, lists and reads, and search where the resource has it |
| `ai.NewAccess()` | Starts with every operation closed |
| `Create`, `Update`, `Delete` | Open each write on its own |
| `Action[A]` | Opens an action of one record, or of the resource as a whole |
| `BulkAction[A]` | Opens an action on a selection |
| `Description(text)` | Tells the client what the records are and when to use them |
| `WithoutFields(&o.Notes)` | Keeps the columns from every client |

The panel refuses to boot an access that opens an action, a bulk action or a delete that the resource doesn't run.

`mcp.New().Action[A]()` opens an action that belongs to no resource: a page's header action, or an [`action.Panel`](../actions/placing-actions.md) that the panel's `Actions` adds. A client runs it without `resource`, under an `actions` scope over every resource. The action's own `Authorize` decides, after the page's for a header action.

## Check what the client can read

`describe-resources` lists what each resource opens, with the schemas of its inputs. `list-records` returns the table's values and `get-record` the View page's. The policy alone decides which records a client reads, also where `WithoutViewPage` leaves the page out.

`WithoutFields` takes a column out of the results, the search, the filters, the sorts, the groups and the summaries, and closes the ways around it:

- A foreign key takes its relationship along. Without `&o.UserID`, no client reads that person's name, or searches, filters, sorts or groups by it.
- A function of the resource may read any column, so computed columns and entries leave the results. A record's values come as its model serializes them, beside the entries of the relationships that stay.
- The value of `RecordTitleAttribute` stands in for the title that `RecordTitleFunc` computes, or the route key where that attribute is kept out too. The global search titles its matches the same way, without details.
- A run's outcomes carry no title, queued or not.

In a [panel with tenants](../tenancy/index.md), a member connects to `/admin/{tenant}/mcp`, whose metadata names that URL. An OAuth token for `/admin/mcp` works there within the tenants that its grant reaches, and one for a tenant's URL works at that URL alone. A [nested resource](../resources/nested-resources.md) takes its parent's key as `parent`, and the server checks access to the parent before it looks for the child.

## Write through the resource

A write that you open runs the resource's validation, hooks, transaction and [write events](../concepts/writes.md). A relationship takes the key of a record that the user could select. Where a required upload rules out creation, the resource's description says so.

`update-record` sends the fields that change, with the `version` from `get-record`. On a stale version it writes nothing and returns the current values, for the client to compare before it tries again.

`run-action` takes one key for a record action, keys or a selection for a bulk action, and no key for an action on the resource as a whole. The policy decides on each record, and a [versioned action](../resources/stale-saves.md#cover-other-edit-paths) takes each one's version. Downloads, navigation and password prompts stay in the panel.

## Confirm destructive runs

A delete, an action marked `Destructive` and one that [requires confirmation](../actions/confirmation.md) answer their first call with `input_required`. The client shows its user what will change, with a box to tick.

It then repeats the call within five minutes, with the encrypted state and the user's answer. The server checks the panel, the tenant, the user, the credential, the tool and the arguments again. One acceptance covers one run, and declining or cancelling changes nothing.

A client that supports URL elicitation alone gets a [link](../../shared/query.md#links-to-actions) to the page of the panel that shows the action, and its user confirms there. A link holds up to 100 records. Where no page can ask, as for an action that the panel adds itself or a panel `WithoutUI`, and for a client that supports neither, the call answers `confirmation_unavailable`.

## Follow queued actions

A [queued action](../actions/queued-actions.md) becomes a task for a client that advertises `io.modelcontextprotocol/tasks`. `tasks/get` gives the credential that started it the share of the jobs that ran and, at the end, each record's outcome. `tasks/cancel` stops the jobs that haven't run. Another client gets the batch's handle, and the panel notifies the user of each record's outcome.

## Limit the rate

A user makes 120 tool calls a minute across their tokens and clients, of which 30 may write or run an action. Each user of a shared OAuth client has limits of their own. `Server` lowers the second, and the panel serves it with `MCP(Server())`:

::include[../../../go/examples/shop/docs/integrations/mcp-server/admin/server.go#integrations/mcp-server/4]{meta='title="admin/server.go"'}

`WriteRateLimit` leaves 20 writes and actions a minute, and `RateLimit` would change the total. A call over a limit gets the error `rate_limited`, with `retryAfter` in seconds.

Each call opens the [span](../deployment/observability.md) `halogen.mcp`, which names its tool and its resource, and neither its arguments nor its rows. A client's writes dispatch the panel's own write events, whose `Actor` is the user and whose `Origin` has the `Kind` `schema.ActivityOriginKindMCP` with the client's name. The [activity log](../resources/activity-log.md) shows both.

## See also

- How-to: [Connect an MCP client](../../shared/connect-clients.md)
- Reference: [MCP tools, results and confirmation](../../shared/mcp-tools.md)
- Testing: [Test the MCP server](../testing/mcp.md)
- Explanation: [One panel, three interfaces](../concepts/three-doors.md)
