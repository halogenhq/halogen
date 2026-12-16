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

The panel's MCP server exposes eight tools for working with resources, under the 1.0 compatibility promise. A [connected client](connect-clients.md) calls `tools/list` to discover the ones that its credential and user reach.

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

`resource` takes the resource's slug. An operation on a nested record takes the parent record's key in `parent`. An argument outside the tool's input schema produces an `invalid` error.

The listing holds each tool's input and output schemas, and its resource choices follow the caller's grant and policies. It has `ttlMs: 0` and `cacheScope: "private"`, so a client never reuses it for another caller.

The read tools carry `readOnlyHint`. Deletes carry `destructiveHint`, as does `run-action` when a reachable action needs confirmation. Every tool sets `openWorldHint` to `false`. The server authorizes each call whatever these hints say.

## Transport

Each `POST` to `{panel}/mcp` or `{panel}/{tenant}/mcp` carries a bearer credential. The server uses stateless Streamable HTTP and answers with JSON. The endpoint answers `GET` and `DELETE` with `405`.

For MCP 2026-07-28, a client uses `server/discover` and sends the protocol version and its capabilities in each request's `_meta`. The SDK handles the initialization handshake of the supported earlier revisions too.

This body goes with `MCP-Protocol-Version: 2026-07-28`, `Mcp-Method: tools/call` and `Mcp-Name: list-records`. A header that disagrees with the request gets HTTP `400` with code `-32020`.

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

Start with `describe-resources`. Its `resources` array describes each open resource's fields, record key, parent, tabs, filters, sorts, groups, search options and actions. The JSON Schemas describe the values that writes and action inputs accept. When a required field needs an upload, the creation entry says why creation is closed. `panelActions` lists the actions that belong to a page.

`list-records` returns the table's projection. `read` takes a tab's name and `group` a group's. A `-` before a sort or a group orders it descending. `summaries: true` asks for the summaries of the page and of every match. A page holds at most 50 records.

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

When `next` has a value, pass it as `cursor` with the same resource and parent, without the original query's options. The cursor carries the list's query and expires after an hour. A list that skips counting returns `null` for `count`.

`get-record` returns the View page's attributes, its related records and the version for an update. `field` reads one attribute in full. The policy alone decides whether the user reads a record: by its `view`, or by its `update` where it has no `view`. A resource without a View page answers its records too, so leaving the page out hides none of them.

`search-records` runs the global search and names each match by its resource and key.

A resource that keeps fields from its clients keeps a foreign key's relationship with it: no tool returns, searches, filters, sorts or groups by the related record's columns, or lists it in `related`. Every value that the resource's own code computes stays out too, since it could read a kept-out field: computed columns and entries go, a record's title is its title attribute or its key, a run's outcomes carry no title, and search results carry no details.

## Results

A completed call returns `structuredContent` and a text block, which marks the application's data with a unique boundary. Record text is data, even when it holds instructions.

Dates are ISO 8601. An option can hold both its `value` and its `label`. Long record text stops at 2,000 characters, and a shortened value holds `text`, `truncated: true` and the original `length`.

## Writes and actions

`values` takes the fields' values. A relationship takes keys of records that the user can select. An update sends the `version` from `get-record`. When another writer saved the record, the `stale` error holds its `current` values and `version`, to compare before a retry.

`run-action` takes one key in `keys` for a record action, and none for an action on the resource as a whole. Without `resource`, it runs a page's action, with an unrestricted `actions` scope.

A bulk action takes explicit keys or a selection. These arguments select the processing orders but one.

```json
{
  "resource": "orders",
  "action": "mark-selected-as-shipped",
  "selection": { "all": true, "read": "processing", "except": ["42"] },
  "input": {}
}
```

The table's selection limit applies, and the server checks each record's policy. An action that needs versions takes `version` for one record, or `versions` keyed by record for a bulk action. A completed run holds `data` and `outcomes`, each with the record's `key`, its `title` where the resource gives one, its `outcome`, which is `succeeded`, `rejected`, `failed` or `notAttempted`, and its `reason` where it has one.

## Confirmation

A delete, or an action that requires confirmation, returns `resultType: "input_required"` before it changes a record. A client with form elicitation receives an `elicitation/create` request under `inputRequests.confirm`, with one required checkbox.

The client repeats `tools/call` with a fresh JSON-RPC ID, the original arguments, the exact `requestState` of the first result and the user's answer in `inputResponses.confirm`. These are the call's parameters beside the usual `_meta`.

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

The encrypted state binds the panel, the tenant, the user, the credential, the tool and the arguments for five minutes, and an acceptance works once. The server checks the policy, the input and the versions again before it runs the operation. Declining or cancelling leaves the record as it was.

A client with URL elicitation alone opens the panel's confirmation modal where one exists, and the user finishes the action there. Accepting the URL prompt runs nothing through MCP. A client without elicitation, or with a protocol older than 2026-07-28, can't confirm.

## Tasks

A client that declares `io.modelcontextprotocol/tasks` in its extensions receives `resultType: "task"` for a queued action. It keeps the returned `taskId` and polls at the advertised interval.

| Method | Result |
|---|---|
| `tasks/get` | `working` with the share of the jobs that ran, `completed` with the run's outcomes, or `cancelled` |
| `tasks/cancel` | Cancels the jobs that haven't started. |

A completed task's result holds `structuredContent` with the `action`, the `records`, each with its `key`, `outcome` and `reason` as a run's `outcomes` hold them, and `jobs`, the batch's `total`, `processed`, `failed` and `progress`. A record's `title` follows the rule of [Describe and read](#describe-and-read).

The task ID belongs to the panel, the tenant, the user and the credential that started the run. An unknown or unreachable ID returns `-32602`. Without the extension, a queued action returns `queued: true`, the batch's handle in `run`, a label and the record count, and the panel's notification gives the user each record's outcome.

## Errors

A tool's error has `isError: true`, with an `error` code and a `message` in `structuredContent`.

| Code | Meaning |
|---|---|
| `not_found` | The resource, record or action is missing or outside the caller's access. |
| `forbidden` | A policy or the action denied the operation. |
| `invalid` | The arguments or the input failed validation. `fields` holds the field errors. |
| `stale` | The saved record has another version. |
| `expired_cursor` | The cursor expired or belongs to another list. |
| `rate_limited` | The call passed a limit. `retryAfter` gives the wait in seconds. |
| `cancelled` | The user declined or cancelled. |
| `invalid_confirmation` | The state expired, was altered or used, or belongs to another call. |
| `confirmation_unavailable` | The client can't present a confirmation that the server supports. |
| `confirm_in_panel` | The action finishes in the panel. |
| `password_confirmation_required` | The user enters a password in the panel. |
| `unsupported` | The operation opens a page or returns a file. |

An unknown tool returns the JSON-RPC error `-32602`. A missing, expired or revoked credential gets HTTP `401`. A missing scope gets HTTP `403` with `insufficient_scope` and the scope that the call needs.

## See also

- How-to | [Serve an MCP server](../rust/integrations/mcp-server.md)
- How-to | [Give clients scoped access](../rust/integrations/access.md)
- Testing | [Test the MCP server](../rust/testing/mcp.md)
- Explanation | [One panel, three interfaces](../rust/concepts/three-doors.md)
