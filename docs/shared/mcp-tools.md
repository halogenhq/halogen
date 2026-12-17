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

A panel's MCP server has eight tools, which work on the records of the resources that the panel opens. The 1.0 compatibility promise covers them. `tools/list` gives a [connected client](connect-clients.md) the tools that its credential and its user reach.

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

`resource` is a resource's slug, and `parent` the key of the parent record of a nested one. A tool refuses an argument that its input schema doesn't have, with the error `invalid`.

Each tool in the listing has its input and output schemas, whose choices of `resource` follow the caller's grant and policies. `ttlMs: 0` and `cacheScope: "private"` keep a client from reusing the listing for another caller.

`readOnlyHint` marks the read tools. `destructiveHint` marks `delete-record`, and `run-action` while an action within reach needs confirmation. `openWorldHint` is `false` on all eight. Hints inform the client alone, and the server authorizes every call.

## Transport

A client sends stateless Streamable HTTP: one `POST` a message, to `{panel}/mcp` or `{panel}/{tenant}/mcp`, with a bearer credential on each. The server answers JSON, and a `GET` or a `DELETE` gets a `405`.

Under MCP 2026-07-28, a client asks `server/discover` and puts the protocol version and its capabilities in each request's `_meta`. Clients of the earlier revisions that the SDK supports start with its initialization handshake.

This body goes with the headers `MCP-Protocol-Version: 2026-07-28`, `Mcp-Method: tools/call` and `Mcp-Name: list-records`. A header that contradicts the body gets HTTP `400` with the code `-32020`.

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

`describe-resources` comes first. Its `resources` hold each open resource's fields, record key, parent, filters, sorts, groups, search options and actions, with the JSON Schemas of what its writes and actions take. `reads` names the list's tabs and the resource's lenses, each lens with filters, sorts, groups and search options of its own. Where a required field needs an upload, the resource says why it takes no creation. `panelActions` holds the actions that belong to no resource and that the user may run: those of a page's header, and those that the panel adds itself.

`list-records` returns the table's columns, 50 records a page at most. Each record has its `key`, `title` and `attributes`, and its `version` where the list has an action that requires versions: `run-action` sends it back in `versions`, with no `get-record` for each. `read` names a tab or a lens, `group` a group, and a leading `-` turns a sort or a group around. `summaries: true` adds the summaries of the page and of every match. An empty list's `structuredContent` can be:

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

Send `next` back as `cursor`, with the same `resource` and `parent` and nothing else: it carries the rest of the query, for an hour. `count` is `null` for a list that counts nothing.

`get-record` returns the View page's attributes, the related records and the `version` that an update sends. `field` asks for one attribute in full.

The policy alone decides whether the user reads a record: by its `view`, or by its `update` where it has no `view`. A resource without a View page answers its records too, so leaving the page out hides none of them.

`search-records` runs the global search, and names each match by its resource and key.

A resource can keep fields from its clients, and then keeps back what would tell them:

- **The relationship of a kept-out foreign key.** No tool returns, searches, filters, sorts or groups by the related record's columns, or lists it in `related`.
- **What the resource's own code computes,** which could read a kept-out field. Computed columns and entries leave the results. A record's title is its title attribute or its key, a run's outcomes have none, and a search result has no details.

## Results

A completed call returns `structuredContent`, and a text block that wraps the application's data in a boundary of its own. Text within it is data, whatever instructions it holds.

A date is ISO 8601, and an option may hold its `value` with its `label`. Text past 2,000 characters is cut, as `text` with `truncated: true` and the `length` of the whole.

## Writes and actions

`values` holds the fields' values, where a relationship takes the key of a record that the user could select. `update-record` sends the `version` that `get-record` gave. If someone saved the record since, the error `stale` holds the `current` values and their `version`, to compare before a retry.

| `run-action` on | Takes |
|---|---|
| One record | One key in `keys` |
| A selection | `keys`, or a `selection`, up to the table's limit |
| The resource as a whole | Neither |
| No resource | `action` without `resource`, for one of `panelActions`. The `actions` scope must cover every resource |

This selection is every processing order but one:

```json
{
  "resource": "orders",
  "action": "mark-selected-as-shipped",
  "selection": { "all": true, "read": "processing", "except": ["42"] },
  "input": {}
}
```

The policy decides on each record. An action that needs versions takes `version` for one record, and `versions` by key for several.

A completed run returns `data` and `outcomes`. Each outcome has the record's `key`, its `outcome`, and its `title` and `reason` where there are any. `outcome` is `succeeded`, `rejected`, `failed` or `notAttempted`.

## Confirmation

A delete, and an action that asks for confirmation, first returns `resultType: "input_required"` and changes nothing. With form elicitation, the client finds an `elicitation/create` request under `inputRequests.confirm`, a form of one required checkbox.

To go on, it calls the tool again under a fresh JSON-RPC ID. It sends the same arguments, the `requestState` as it came, and the user's answer in `inputResponses.confirm`, beside the usual `_meta`:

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

The state is encrypted, lasts five minutes and serves one acceptance. It binds the panel, the tenant, the user, the credential, the tool and the arguments. Before the operation runs, the server checks the policy, the input and the versions again. Declining or cancelling changes nothing.

With URL elicitation alone, the client opens the page of the panel that shows the action, whose modal asks the user, and the run finishes there. The URL names the record, or up to 100 of them, as [a link to an action](query.md#links-to-actions) does. Accepting that prompt runs nothing over MCP. A client without elicitation, or on a protocol before 2026-07-28, can't confirm, and no page asks about an action that the panel adds itself or about more records.

## Tasks

A client that declares the extension `io.modelcontextprotocol/tasks` gets `resultType: "task"` for a queued action, with a `taskId` to poll at the interval that the result gives.

| Method | Result |
|---|---|
| `tasks/get` | `working` with the share of the jobs that ran, `completed` with the run's outcomes, or `cancelled` |
| `tasks/cancel` | Cancels the jobs that haven't started |

A completed task holds `action`, `records` and `jobs` in `structuredContent`. Each of `records` has a `key`, an `outcome` and a `reason`, and a `title` by the rule of [Describe and read](#describe-and-read). `jobs` counts the batch, in `total`, `processed`, `failed` and `progress`.

A task answers the panel, the tenant, the user and the credential that started it. Any other caller, and an unknown ID, get `-32602`. A client without the extension gets `queued: true`, the batch's handle in `run`, a label and the number of records. The panel's notification then tells the user each record's outcome.

## Errors

A tool's error is a result with `isError: true`, whose `structuredContent` holds an `error` code and a `message`.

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
| `confirmation_unavailable` | The client can't ask its user in a way that the server supports, or no page of the panel can. |
| `confirm_in_panel` | The action finishes in the panel. |
| `password_confirmation_required` | The user enters a password in the panel. |
| `unsupported` | The operation opens a page or returns a file. |

Other failures come before any tool runs:

| Cause | Answer |
|---|---|
| An unknown tool | JSON-RPC error `-32602` |
| A missing, expired or revoked credential | HTTP `401` |
| A scope that the credential lacks | HTTP `403` with `insufficient_scope` and the scope |

## See also

- How-to | [Serve an MCP server](../rust/integrations/mcp-server.md)
- How-to | [Give clients scoped access](../rust/integrations/access.md)
- Testing | [Test the MCP server](../rust/testing/mcp.md)
- Explanation | [One panel, three interfaces](../rust/concepts/three-doors.md)
