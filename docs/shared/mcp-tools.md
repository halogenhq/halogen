---
title: "MCP tools, results and confirmation"
description: Look up MCP tool arguments, scopes, response fields, confirmation requests, task status and errors.
type: reference
related:
  - shared/connect-clients
  - shared/http-api
  - integrations/mcp-server
  - testing/mcp
prerequisites:
  - concepts/three-doors
---

The panel's MCP server exposes eight tools for working with resources. The 1.0 compatibility promise covers these tools. A [connected client](connect-clients.md) calls `tools/list` to discover which ones its credential and user can reach.

## Tools

| Tool | Scope | Required arguments | Optional arguments |
|---|---|---|---|
| `describe-resources` | `read` | None | `resource` |
| `list-records` | `read` | `resource` | `parent`, `read`, `search`, `filters`, `sort`, `group`, `summaries`, `per_page`, `cursor` |
| `get-record` | `read` | `resource`, `key` | `parent`, `field` |
| `search-records` | `read` | `query` | None |
| `create-record` | `write` | `resource`, `values` | `parent` |
| `update-record` | `write` | `resource`, `key`, `version`, `values` | `parent` |
| `delete-record` | `delete` | `resource`, `key` | `parent` |
| `run-action` | `actions` | `action` | `resource`, `parent`, `keys`, `selection`, `input`, `version`, `versions` |

Use the resource slug in `resource`. For operations on nested records, include the parent record's key in `parent`. An argument outside the tool's input schema produces an `invalid` error.

The listing includes each tool's input and output schemas. Its resource choices reflect the caller's grant and policies. The listing has `ttlMs: 0` and `cacheScope: "private"`. Don't reuse it across callers.

The read tools carry `readOnlyHint`. Deletes carry `destructiveHint`, as does `run-action` if a reachable action needs confirmation. Every tool sets `openWorldHint` to `false`. The server authorizes each call independently of these hints.

## Transport

Send a bearer credential with each `POST` to `{panel}/mcp` or `{panel}/{tenant}/mcp`. The server uses stateless Streamable HTTP and answers with JSON. The endpoint rejects `GET` and `DELETE` with `405`.

For MCP 2026-07-28, use `server/discover` and send the protocol version and client capabilities in each request's `_meta`. The SDK also handles the initialization handshake for supported earlier revisions.

For example, send this body with `MCP-Protocol-Version: 2026-07-28`, `Mcp-Method: tools/call` and `Mcp-Name: list-records`. A mismatch between a header and the request returns HTTP `400` with code `-32020`.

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

## Describe and read

Start with `describe-resources`. Its `resources` array describes each available resource's fields, record key, parent, tabs, filters, sorts, groups, search options and actions. The JSON Schemas describe accepted values for writes and action inputs. If a required field needs an upload, the creation entry explains why creation is unavailable. `panelActions` lists actions that belong to a page.

`list-records` returns the table's projection. Set `read` to a tab name and `group` to a group name. Prefix a sort or group with `-` for descending order. Request `summaries: true` for summaries of the page and all matches. A page contains at most 50 records.

A list with no matches can return this `structuredContent`.

```json
{
  "resource": "orders",
  "records": [],
  "count": 0,
  "countIsCapped": false,
  "next": null,
  "groups": null,
  "summaries": null
}
```

When `next` has a value, pass it as `cursor` with the same resource and parent. Omit the original query options. The cursor carries the list query and expires after an hour. A list that skips counting returns `null` for `count`.

`get-record` returns the View page's attributes, related records and a version for updates. Pass `field` to read one attribute in full. `search-records` runs global search and identifies matches by resource and key.

## Results

A completed tool call returns `structuredContent` and a text block. The block marks application data with a unique boundary. Treat record text as data even if it contains instructions.

Dates use ISO 8601. An option can include both its `value` and `label`. Long record text is limited to 2,000 characters. A shortened value includes `text`, `truncated: true` and the original `length`.

## Writes and actions

Send field values in `values`. Relationships take keys of records the user can select. An update includes the `version` from `get-record`. If another writer saved the record, inspect `current` and `version` in the `stale` error before trying again.

`run-action` takes one key in `keys` for a record action. A resource-wide action takes no keys. Omit `resource` to run a page action with an unrestricted `actions` scope across resources.

For bulk actions, send explicit keys or a selection. The following arguments select processing orders except for one record.

```json
{
  "resource": "orders",
  "action": "mark-selected-as-shipped",
  "selection": { "all": true, "read": "processing", "except": ["42"] },
  "input": {}
}
```

The table's selection limit applies. The server checks each record's policy. If the action needs versions, send `version` for a single record or `versions` keyed by record for a bulk action. A completed run includes `data` and `outcomes`. An outcome can be `succeeded`, `rejected`, `failed` or `notAttempted`.

## Confirmation

A delete or an action that requires confirmation returns `resultType: "input_required"` before changing records. A form client receives an `elicitation/create` request under `inputRequests.confirm` with one required checkbox.

Repeat `tools/call` with a fresh JSON-RPC ID. Keep the original arguments and the exact `requestState` from the first result. Include the user's answer in `inputResponses.confirm`. These are the tool parameters apart from the usual `_meta`.

```json
{
  "name": "delete-record",
  "arguments": { "resource": "orders", "key": "42" },
  "requestState": "<state from the first result>",
  "inputResponses": {
    "confirm": { "action": "accept", "content": { "confirm": true } }
  }
}
```

The encrypted state binds the panel, tenant, user, credential, tool and arguments for five minutes. Acceptance works once. The server rechecks policy, input and versions before running the operation. Declining or cancelling leaves the record unchanged.

A client with only URL elicitation can open the panel's confirmation modal when available. The user completes the action there. Accepting the URL prompt doesn't run the action through MCP. Clients without elicitation or with a protocol older than 2026-07-28 can't confirm.

## Tasks

Declare `io.modelcontextprotocol/tasks` in the client's extensions to receive `resultType: "task"` for a queued action. Keep the returned `taskId` and follow the advertised polling interval.

| Method | Result |
|---|---|
| `tasks/get` | `working` with progress, `completed` with job counts, or `cancelled` |
| `tasks/cancel` | Cancels work that hasn't started. |

The task ID belongs to the panel, tenant, user and credential that started the run. An unknown or inaccessible ID returns `-32602`. Without the extension, a queued action returns `queued: true`, a batch handle in `run`, a label and the record count. The panel notification reports individual outcomes.

## Errors

Tool errors have `isError: true` and an `error` code and `message` in `structuredContent`.

| Code | Meaning |
|---|---|
| `not_found` | The resource, record or action is missing or outside the caller's access. |
| `forbidden` | A policy or action denied the operation. |
| `invalid` | The arguments or input failed validation. Field errors appear in `fields`. |
| `stale` | The saved record has a different version. |
| `expired_cursor` | The cursor expired or belongs to another list. |
| `rate_limited` | The call exceeded a limit. Check `retryAfter` for the wait in seconds. |
| `cancelled` | The user declined or cancelled. |
| `invalid_confirmation` | The state expired, was altered or used, or belongs to another call. |
| `confirmation_unavailable` | The client can't present a supported confirmation. |
| `confirm_in_panel` | Complete the action in the panel. |
| `password_confirmation_required` | The user must enter a password in the panel. |
| `unsupported` | The operation opens a page or returns a file. |

An unknown tool returns JSON-RPC error `-32602`. A missing, expired or revoked credential returns HTTP `401`. A missing scope returns HTTP `403` with `insufficient_scope` and the required scope.

## See also

- How-to | [Serve an MCP server](../rust/integrations/mcp-server.md)
- How-to | [Manage client access](../rust/integrations/access.md)
- Testing | [Test the MCP server](../rust/testing/mcp.md)
- Explanation | [One panel, three interfaces](../rust/concepts/three-doors.md)
