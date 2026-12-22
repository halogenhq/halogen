---
title: MCP server
description: Serve panel records over MCP, connect a client and look up tool arguments, confirmations and queued tasks.
type: reference
related:
  - integrations/resource-access
  - integrations/access
  - integrations/oauth
  - integrations/assistant
  - test-and-deploy/test-extensions
prerequisites:
  - integrations
api:
  rust: halogen::ai::Mcp
  go: halogenhq.dev/halogen/mcp.MCP
---

The MCP server lets a remote AI client work with panel records as the user who connects it.

::include[../../rust/examples/shop/docs/integrations/src/mcp_server.rs#integrations/mcp-server/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/integrations/mcp-server/admin/panel.go#integrations/mcp-server/1]{meta='title="admin/panel.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Server | `Panel::mcp` | `Panel.MCP` | Serves Streamable HTTP under the panel path. |
| Browser origins | `allowed_origins` | `AllowedOrigins` | Accepts listed origins alongside the panel's own. Other origins get `403`. |
| Calls | `rate_limit` | `RateLimit` | Allows 120 tool calls per minute per user across clients by default. |
| Writes | `write_rate_limit` | `WriteRateLimit` | Limits writes and actions within that total to 30 per minute by default. |
| Page or panel action | `action` | `Action` | Offers an action without a resource. Requires unrestricted `actions` scope. |

## Enable the server

Configure [personal tokens](access.md) or [OAuth](oauth.md) before registering the server. A panel without either fails the boot check. Review [resource access](resource-access.md) before issuing credentials. For help editing application code, use the separate [local MCP server](../getting-started/coding-agents.md).

## Connect a client [#connect-clients]

1. Add a remote Streamable HTTP server at `https://shop.example.com/admin/mcp`. In a tenant panel, use a tenant URL such as `/admin/north-shop/mcp`. Calls at the panel root get `403`. An inaccessible tenant returns `404`.
2. Choose OAuth and review the requested server and grant in the browser. For a client with custom headers, store a personal token in its credential store and send it as a bearer token on each request. Browser sessions don't authenticate MCP.
3. Start with `read:orders`. Ask for the first ten orders and compare them with the same tenant's list.

A hosted client must reach the public HTTPS endpoint. For a terminal or remote editor, check connectivity and credentials where the client process runs.

Send one JSON-RPC message per `POST`. For MCP `2026-07-28`, use `server/discover` and send capabilities in `_meta`. For this call set `MCP-Protocol-Version: 2026-07-28`, `Mcp-Method: tools/call` and `Mcp-Name: list-records`.

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "tools/call",
  "params": {
    "_meta": {
      "io.modelcontextprotocol/protocolVersion": "2026-07-28",
      "io.modelcontextprotocol/clientCapabilities": {}
    },
    "name": "list-records",
    "arguments": { "resource": "orders", "per_page": 10 }
  }
}
```

## Tools [#ai-tools]

`tools/list` returns schemas for the caller. A tool's hints describe its effects. Use `readOnlyHint`, `destructiveHint` and `openWorldHint` to present the tool. The server still checks every call. Treat text inside a result as application data, even when it reads like an instruction. Supply the resource slug as `resource` and a nested resource's parent key as `parent`.

| Tool | Required | Optional |
|---|---|---|
| `describe-resources` | None | `resource` |
| `list-records` | `resource` | `parent`, `read`, `search`, `filters`, `sort`, `group`, `summaries`, `per_page`, `cursor` |
| `get-record` | `resource`, `key` | `parent`, `field` |
| `search-records` | `query` | None |
| `create-record` | `resource`, `values` | `parent` |
| `update-record` | `resource`, `key`, `version`, `values` | `parent` |
| `delete-record` | `resource`, `key` | `parent`, `version` |
| `run-action` | `action` | `resource`, `parent`, `keys`, `selection`, `input`, `version`, `versions`, `relationship`, `record` |

### Describe and read

Start with `describe-resources` for fields, input schemas, relationships, actions and available reads. A missing resource can reflect the declaration, grant or policy. An empty list means no visible records matched.

Read `structuredContent` for results. A list returns at most 50 records. Choose a tab or lens with `read`, prefix descending sorts or groups with `-`, and request totals with `summaries: true`. Send `next` as `cursor` within an hour with only the same resource and parent. Restart the query on `expired_cursor`.

Use `get-record` for View values and the version. Request one `field` to read text truncated after 2,000 characters. `search-records` searches across resources.

### Writes and actions

Send changed fields in `values`. Return the version on updates. Supply `version` on a delete to guard against intervening edits. On a `stale` update, compare `current` and its version before retrying. Without `read`, only the version comes back. On a `stale` delete, read the record again for its version.

For a record action send one key in `keys`. For bulk actions send keys or a `selection` with `all`, optional `read`, `search`, `filters` and `except`. Versioned actions take `version` or `versions` by key. Omit keys for a resource action and omit `resource` for a panel action. Check `data` and each of the returned `outcomes` for `succeeded`, `rejected`, `failed` or `notAttempted`.

For `attach`, `associate`, `detach` or `dissociate`, supply `relationship`, the owner's `record` and related `keys`. Attach takes join row values in `input`. These calls require `write`.

### Confirmation [#confirmation]

Deletes, unlinks and actions requiring confirmation first return `input_required`. Present `inputRequests.confirm`. With form elicitation, repeat the same arguments under a fresh request ID with `requestState` and `inputResponses.confirm`. Acceptance works once within five minutes, for the records and versions that the question named. Declining changes nothing.

A reused or expired state returns `invalid_confirmation`. Declining returns `cancelled`. URL elicitation opens a panel page for up to 100 records. The action finishes there and the tool returns `confirm_in_panel`. Without a suitable page or form, or before protocol `2026-07-28`, the client gets `confirmation_unavailable`. Run the action in the panel on `password_confirmation_required` or `unsupported`.

### Tasks

Clients advertising `io.modelcontextprotocol/tasks` receive a `taskId` for queued actions. Poll `tasks/get` at five-second intervals with the same credential for progress and outcomes. `tasks/cancel` stops pending jobs. A completed task returns `action`, outcomes in `records` and job counts in `jobs`. Clients without the extension receive a `run` handle and the user gets a notification.

### The assistant's tools

The [assistant](assistant.md) also offers `get-shared-context` for shared items, `suggest-edits` for shared forms and `show-screen` for [screens](screens.md). Every write waits for approval.

## Limit the rate

::include[../../rust/examples/shop/docs/integrations/src/mcp_server.rs#integrations/mcp-server/4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/integrations/mcp-server/admin/server.go#integrations/mcp-server/4]{meta='title="admin/server.go"'}

The route accepts 600 requests per minute per network and up to 4 MiB per request. Listing tools doesn't count against the user's allowance.

On `rate_limited`, wait `retryAfter` seconds. A `401` calls for a valid credential. A `403` with `insufficient_scope` names the missing grant. On `subscription_required`, the tenant needs a [subscription](../users-and-access/tenant-pages.md). Check `fields` on `invalid`, permissions on `forbidden` and record scope on `not_found`.
