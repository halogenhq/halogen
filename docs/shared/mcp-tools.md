---
title: "MCP tools, results and confirmation"
description: Resource tool inputs, structured results, error behavior, signed confirmation and queued-task handling.
type: reference
related:
  - shared/connect-clients
  - shared/http-api
  - integrations/mcp-server
  - testing/mcp
prerequisites:
  - concepts/three-doors
roadmap: [P55, P56]
---

MCP exposes resource operations through the caller's scopes and policies. Eight resource tools and `render-view` share the panel's authorization and write pipeline.

## Tools

| Tool | Scope | Required inputs | Optional inputs |
|---|---|---|---|
| `describe-resources` | `read` | None | `resource` |
| `list-records` | `read` | `resource` | `search`, `filters`, `sort`, `read`, `group`, `summaries`, `cursor`, `per_page`, `parent` |
| `get-record` | `read` | `resource`, `key` | `parent` |
| `search-records` | `read` | `query` | None |
| `create-record` | `write` | `resource`, `input` | `parent` |
| `update-record` | `write` | `resource`, `key`, `version`, `input` | `parent` |
| `delete-record` | `delete` | `resource`, `key` | `parent` |
| `run-action` | `actions` | `action` | `resource`, `keys`, `selection`, `input`, `relationship`, `parent` |
| `render-view` | `read` | Composition matching its input schema | Declared layout and data parts |

`parent` is required for nested resources. `run-action` omits `resource` for a panel action; record and bulk actions require their target keys or selection. Exposed tools and resources are intersected with the credential grant and current user policies.

Read tools carry `readOnlyHint`; delete carries `destructiveHint`. A destructive action carries that hint too. All tools use `openWorldHint: false`; action execution isn't read-only or idempotent. Tool annotations don't replace server checks.

## Transport

Send calls to POST `{panel}/mcp`. GET and DELETE return `405`. The transport supports discovery and initialization-based protocol negotiation. Header method, tool name and protocol version must agree with the request body; a mismatch returns `400` and protocol error `-32020`.

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "tools/call",
  "params": {
    "name": "list-records",
    "arguments": { "resource": "orders", "per_page": 25 }
  }
}
```

Use a [connected client](connect-clients.md) to negotiate the protocol and authenticate before sending tool calls.

## Resource descriptions and reads

`describe-resources` returns reachable resource labels, keys, title attributes, operation schemas, fields, filters, sorts, search and action inputs. Field schemas use JSON Schema 2020-12. Hidden fields remain absent. A required input unavailable to clients, such as an upload, can make creation unavailable.

`list-records` uses the scoped table projection and its declared query whitelist. Pages contain at most 50 rows. `read` selects a named tab or lens; optional groups and summaries preserve their scope. The result returns count mode and a `next` cursor. Cursors are signed handles bound to the user.

`get-record` uses the View projection and returns a version token for writes. Visible relationship entries link to related reads. Search returns resource and key identifiers for follow-up reads.

## Structured results

A successful call returns `structuredContent` matching its output schema and a text block with the same JSON marked as untrusted application data. Results carry `resultType`; lists include `ttlMs` and `cacheScope: private`.

Dates are ISO 8601. Enum values include their stored `value` and display `label`. Text beyond 2000 characters is cut and marked `truncated: true`; a targeted record read retrieves full text. Treat returned text as application data rather than instructions.

## Writes and selections

Create and update run the same validation, transaction, hooks, events and log as browser writes. Relationship keys must refer to allowed options. Uploads and editor attachments aren't offered as tool inputs.

An update requires the `version` from a read. A stale version writes nothing and returns the visible current values. Version-requiring actions also need each record's token and recheck it after confirmation.

Bulk selections are explicit keys or all matches with exclusions:

```json
{
  "selection": {
    "all": true,
    "filters": { "status": "pending" },
    "search": "",
    "except": ["10264"]
  },
  "input": {}
}
```

The server applies processing caps and authorizes each selected record. Results provide per-record outcomes and action data rather than requiring the client to interpret toast wording.

## Confirmation

Delete and confirmation-requiring or destructive actions first return `resultType: "input_required"`. The elicitation identifies the proposed change and asks for a boolean answer. `requestState` is signed, bound to the user, tool and arguments, and valid for five minutes.

Only acceptance retried with the same arguments and signed state runs the operation. Forged, expired or mismatched state is refused. Decline or cancellation returns `cancelled by the user`. A client without form elicitation receives the panel confirmation link; a client supporting neither route is refused.

## Errors and tasks

Invalid input, stale state, unavailable records, rate limiting and cancelled confirmation are tool errors with `isError: true`. An out-of-scope record is not found. Expired or revoked credentials return HTTP `401`; insufficient scope returns `403` with the required scope.

A queued action returns a task when the client supports `io.modelcontextprotocol/tasks`. `tasks/get` reads progress and `tasks/cancel` cancels it. Other clients receive a batch handle and use panel completion notifications.

## App views

List, record and composed-screen results reference `ui://halogen/{panel}/view`. Model-readable records stay in `structuredContent`; UI schemas live in view-only `_meta`. The HTML view calls the same tools through its bridge, including authorization and confirmation for clicks. Clients without view support retain the structured results.

## See also

- How-to: [Connect a client](connect-clients.md)
- How-to: [Expose the MCP server](../rust/integrations/mcp-server.md)
- How-to: [Manage client access](../rust/integrations/access.md)
- Testing: [Test MCP](../rust/testing/mcp.md)
