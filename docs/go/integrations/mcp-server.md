---
title: Serve an MCP server
description: Open chosen records and actions of a Go panel to AI clients over MCP, keep private fields back and confirm destructive runs.
type: how-to
related:
  - integrations/resource-access
  - integrations/access
  - shared/ai-tools
  - shared/connect-clients
  - testing/mcp
prerequisites:
  - integrations
---

Shop's warehouse staff ask an AI client to look up orders and to mark them shipped. The client acts as one of the panel's users. A call runs when the resource opens the operation, the credential grants it and the user's policy allows it.

The server runs on the official [Go SDK](https://github.com/modelcontextprotocol/go-sdk) and works on the panel's records. The [local tools for coding agents](../getting-started/coding-agents.md) are another server, for the application's code. The 1.0 compatibility promise covers both.

## Enable the server

Clients need credentials, so set up [personal access tokens](access.md) first. This `Panel` function registers the token store, the database notifications and Shop's resources, and passes `mcp.New()` to `MCP`:

::include[../../../go/examples/shop/docs/integrations/mcp-server/admin/panel.go#integrations/mcp-server/1]{meta='title="admin/panel.go"'}

The server answers Streamable HTTP at `POST /admin/mcp`, and in a panel with tenants at `/admin/{tenant}/mcp` too. Any other method gets a `405`. The route has no session and no CSRF check: each request carries a bearer credential, and a browser's session authenticates none. A request without a credential gets MCP's `401` challenge, which points the client at the metadata under `/.well-known/oauth-protected-resource/admin/mcp`.

With [`OAuth`](oauth.md), a client asks its user for access in place of a token. A panel with neither source of credentials fails its `Register`, and the application doesn't start:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel: its MCP server accepts no credential: keep personal access tokens with AccessTokens(ai.NewAccessTokens("halogen_access_tokens")), or let clients ask for access with OAuth(ai.NewOAuthServer("halogen_oauth"))
```

A client in a browser sends an `Origin`, and any but the panel's own gets a `403`. `mcp.New().AllowedOrigins("https://claude.ai")` admits another.

## Choose what each resource opens

Each resource's `AI` function decides what clients discover, read, write and run, and what the assistant reaches too. A resource opens its reads unless it says otherwise, so review each one before you hand out a credential. [Choose what each resource opens to AI](resource-access.md) covers its setters, the fields that it keeps from every client, and an action that belongs to no resource, which `mcp.New().Action[A]()` opens to clients.

What scripts reach through the [HTTP API](http-api.md) is declared apart, with `API`, which opens nothing unless set. Opening one interface opens nothing in the other.

## Check what the client can read

`describe-resources` lists what each resource opens, with the JSON Schemas of its inputs, whose titles and choices are in the user's language, as the panel shows them. `list-records` returns the table's values, `get-record` the View page's, and `search-records` runs the global search.

The policy alone decides which records a client reads. A resource whose `WithoutViewPage` leaves the View page out still answers its records, so give its policy a `View` that denies whoever may not read one.

A record leaves out what the panel hides from the user. A field that [`WithoutFields` keeps](resource-access.md#keep-fields-from-every-ai) leaves the results, the search, the filters, the sorts, the groups and the summaries too.

In a [panel with tenants](../../users-and-access/tenancy.md), a member connects to `/admin/{tenant}/mcp`, whose metadata names that URL, and the account page shows that URL beside a new token. The panel's own URL, `/admin/mcp`, answers every call with a `403`: a call runs under a tenant, as the panel's pages do, since the checks that decide it, and the hooks that answer them, such as a roles plugin's, hold per tenant. An OAuth token for `/admin/mcp` works under each tenant that its grant reaches, and one for a tenant's URL works at that URL alone. [Keep a consent per server](oauth.md#keep-a-consent-per-server) lists the URLs that a client may ask for. A [nested resource](../../resources/relation-managers.md) takes its parent's key as `parent`, and the server checks access to the parent before it looks for the child.

## Write through the resource

A write that you open runs the resource's validation, hooks, transaction and [write events](../concepts/writes.md). A relationship takes the key of a record that the user could select. Where a required upload rules out creation, the resource's description says so.

`update-record` sends the fields that change, with the `version` from `get-record`. On a stale version it writes nothing and returns the current values, for the client to compare before it tries again.

`run-action` takes one key for a record action, keys or a selection for a bulk action, and no key for an action on the resource as a whole. The policy decides on each record, and a [versioned action](../../resources/lifecycle-hooks.md#cover-other-edit-paths) takes each one's version. Downloads, navigation and password prompts stay in the panel.

## Confirm destructive runs

A delete, an action marked `Destructive` and one that [requires confirmation](../actions/confirmation.md) answer their first call with `input_required`. The client shows its user what will change, with a box to tick.

The client then repeats the call within five minutes, with the encrypted state and the user's answer. The server checks the panel, the tenant, the user, the credential, the tool and the arguments again. One acceptance covers one run, and declining or cancelling changes nothing.

A client that supports URL elicitation alone gets a [link](../../shared/query.md#links-to-actions) to the page of the panel that shows the action, and its user confirms there. A link holds up to 100 records. The call answers `confirmation_unavailable` in three cases:

- The client supports neither form nor URL elicitation.
- The client speaks a protocol before MCP 2026-07-28, which can't ask.
- No page can ask, as for an action that the panel adds itself or a panel `WithoutUI`, and the client takes no form.

## Follow queued actions

A [queued action](../actions/queued-actions.md) becomes a task for a client that advertises `io.modelcontextprotocol/tasks`. `tasks/get` gives the user who started it, through the same credential, the share of the jobs that ran and, at the end, each record's outcome. `tasks/cancel` stops the jobs that haven't run. Another client gets the batch's handle, and the panel notifies the user of each record's outcome.

## Limit the rate

A user makes 120 tool calls a minute across their tokens and clients, of which 30 may write or run an action. Listing the tools doesn't count, and each user of a shared OAuth client has limits of their own. `Server` lowers the second, and the panel serves it with `MCP(Server())`:

::include[../../../go/examples/shop/docs/integrations/mcp-server/admin/server.go#integrations/mcp-server/4]{meta='title="admin/server.go"'}

`WriteRateLimit` leaves 20 writes and actions a minute, and `RateLimit` would change the total. A call over a limit gets the error `rate_limited`, with `retryAfter` in seconds. Before any credential is read, the route itself takes 600 requests a minute from one network, an IPv4 address or an IPv6 `/64`, each with a body of up to 4 MiB.

Each call opens the [span](../deployment/observability.md#export-traces) `halogen.mcp`, which names its tool and its resource, and neither its arguments nor its rows. A client's writes dispatch the panel's [write events](../reference/events.md#write-events), whose `Actor` is the user. Their `Origin` has the `Kind` `schema.ActivityOriginKindMCP`, the client's name as `Client` and the token's ID as `Token`. The [activity log](../../resources/activity-log.md#understand-recorded-events) shows such a write as “Olivia Martin via Claude”.

## See also

- How-to: [Connect an MCP client](../../shared/connect-clients.md)
- Reference: [AI tools, results and confirmation](../../shared/ai-tools.md)
- Testing: [Test the MCP server](../testing/mcp.md)
- Explanation: [One panel, three interfaces](../concepts/three-doors.md)
