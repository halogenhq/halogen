---
title: "MCP tools, results and confirmation"
description: The MCP server's tools and their arguments, structured results, tool errors, the user's confirmation and queued runs as tasks.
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

A panel's MCP server offers the same eight tools whatever the panel's size, with `render-view` beside them, and `describe-resources` gives the model each resource's shape when it asks. Every call runs as the signed-in user, within the credential's scopes and the user's policies, through the panel's own handlers.

The server is experimental: it stays outside 1.0's compatibility promise, and its tools may change in a minor release.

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
| `render-view` | `read` | A composition that matches its input schema | Its declared layout and data parts |

Each tool takes only its own arguments: another is an error that names it. A nested resource's tools require its parent record's key as `parent`. `run-action` without `resource` runs an action of one of the panel's pages, which `describe-resources` lists in `panelActions`, with a credential that grants `actions` over every resource.

The server lists a tool when some resource opens it to the credential and the user. The read tools carry `readOnlyHint`, `delete-record` carries `destructiveHint`, and so does `run-action` when an action it reaches can't be undone. `run-action` is neither read-only nor idempotent, and every tool carries `openWorldHint: false`. The hints help a client choose; the server checks every call whatever they say.

## Transport

A client calls `POST {panel}/mcp`, or `POST {panel}/{tenant}/mcp` under a tenant of the user's, with a bearer credential. `GET` and `DELETE` answer `405`. The server answers MCP 2026-07-28's `server/discover` and each request's own protocol version and capabilities, in `_meta`, and the initialize handshake of earlier versions. The `MCP-Protocol-Version`, `Mcp-Method` and `Mcp-Name` headers must agree with the body, or the call answers `400` with the error `-32020`.

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "tools/call",
  "params": {
    "name": "list-records",
    "arguments": { "resource": "orders", "read": "pending", "per_page": 25 }
  }
}
```

A [connected client](connect-clients.md) negotiates the protocol and sends the credential for you.

## Describe and read

`describe-resources` answers each resource that the client reaches: its label, description, key and title attribute, its fields with the JSON Schema 2020-12 of their values and their options, its list's tabs, filters, sorts, groups and search, the JSON Schemas of what `create-record` and `update-record` take, its actions with their input schemas and whether each asks the user first, runs on the queue or requires versions, the parent resource of a nested one, and the tools that apply to it. A field that the user may not see is absent. A form that requires an upload makes `create-record` unavailable, with the reason.

`list-records` reads the list's table projection through the resource's scope, at most 50 records a page, with the count that the list keeps and a `next` cursor. `read` names one of the list's tabs, `group` one of its groups, with a leading `-` for the highest value first, and `summaries: true` adds the columns' summaries of the page and of every record that matches. A cursor is a handle encrypted for the user and the list it came from, and it continues the list alone.

`get-record` reads the View page's projection, with links to the related records that the client may read and the record's version for a later write. `field` reads one attribute whole. `search-records` runs the panel's global search and answers each record's resource and key.

## Results

A call answers `structuredContent` that matches the tool's output schema, and a text block that holds the same JSON inside a boundary marked as the application's untrusted data, which a model reads and never obeys. Lists carry `ttlMs: 0` and `cacheScope: private`.

Dates are ISO 8601. A value from a list of options carries its `value` and its `label`. A text longer than 2,000 characters comes cut, as `{ "text", "truncated": true, "length" }`, and `get-record` with `field` reads it whole.

## Writes and actions

`create-record` and `update-record` take the form's fields in `values` and run the resource's validation, transaction, hooks, write events and log. A relationship takes the key of a record the user may choose, and uploads and editors' attachments aren't offered. An update takes the `version` that a read gave: when someone saved the record since, it writes nothing, and the error holds the fields' current values and version.

`run-action` runs a record action on one key in `keys`, a bulk action on several keys or a selection, and an action of the resource on none. A selection is `{ "keys": [..] }`, or every record that a tab, a search and filters match, but those it excepts:

```json
{
  "resource": "orders",
  "action": "mark-selected-as-shipped",
  "selection": { "all": true, "read": "processing", "except": ["10264"] },
  "input": {}
}
```

The selection holds at most the table's processing cap, and the run authorizes each record as the panel does. An action that requires versions takes `version` for a record, or `versions` by key for a selection of keys, and refuses a selection of every match. The answer holds `outcomes`, one per record with its `key`, `title`, `outcome` (`succeeded`, `rejected`, `failed` or `notAttempted`) and `reason`, and the action's `data`.

## Confirmation

`delete-record`, and `run-action` on an action that is destructive or asks the user first, answer the first call with `resultType: "input_required"`. Its `inputRequests` hold one `elicitation/create` under `confirm`: a form whose message names what changes and whose one required boolean is `confirm`. Its `requestState` is encrypted with the application's key and bound to the panel, the tenant, the user, the credential, the tool and a digest of the arguments, for five minutes.

The client calls the tool again, with a JSON-RPC ID of its own, the same arguments, the `requestState` unchanged and the user's answer under `inputResponses.confirm`:

```json
{
  "name": "delete-record",
  "arguments": { "resource": "orders", "key": "10263" },
  "inputResponses": { "confirm": { "action": "accept", "content": { "confirm": true } } },
  "requestState": "eyJpdiI6..."
}
```

An accepted answer runs the call once, and every check of the run, its policy, versions and input, runs again first. `decline` and `cancel` end the call with the tool error `cancelled`. A state that is forged, expired, of other arguments or used before is the tool error `invalid_confirmation`, and an answer that is missing asks again.

A client that declares URL elicitation alone gets a link to the panel's modal of the action on its row, where the user confirms and runs it; its `accept` answers `confirm_in_panel` and runs nothing. An action that has no such modal, a client that declares no elicitation, and a client of a protocol older than MCP 2026-07-28 get the tool error `confirmation_unavailable`.

## Tasks

A queued action answers `resultType: "task"`, with the task's `taskId`, its status `working` and the interval to poll at, when the call declares the `io.modelcontextprotocol/tasks` extension. `tasks/get` answers `working` with the share of its jobs that ran, `completed` with the counts of its jobs once they all ran, or `cancelled`, and `tasks/cancel` skips the jobs that haven't started. A task's ID is a handle encrypted for the user and the credential that started it: any other caller, and an unknown ID, gets `-32602`. A call without the extension answers at once with `queued: true`, the batch's handle as `run`, the action's label and its record count. The user's notification in the panel tells each record's outcome once the run ends.

## Errors

A tool error has `isError: true` and `structuredContent` with its `error` and `message`:

| Error | Means |
|---|---|
| `not_found` | No such resource, record or action, or none open to the caller |
| `forbidden` | A policy or the action's `authorize` denies it |
| `invalid` | Arguments or input that aren't valid, with each field's messages in `fields` |
| `stale` | A version that someone's save changed, with the `current` values and `version` |
| `expired_cursor` | A cursor of another list, or older than an hour |
| `rate_limited` | A limit's calls are spent, with `retryAfter` in seconds |
| `cancelled` | The user declined or cancelled the confirmation |
| `invalid_confirmation` | A forged, expired, reused or mismatched `requestState` |
| `confirmation_unavailable` | A client that can't ask its user |
| `confirm_in_panel` | The user confirms and runs the action in the panel |
| `password_confirmation_required` | An action that asks for the user's password, which runs in the panel |
| `unsupported` | An action that answers with a file or opens a page, which runs in the panel |

A credential that is missing, expired or revoked answers HTTP `401`, and a grant that lacks a scope answers `403` with `error="insufficient_scope"` and the scope to ask for.

## App views

A list, a record or a composed screen refers to `ui://halogen/{panel}/view`. The records that a model reads stay in `structuredContent`, and the view's UI schema lives in its `_meta`. The HTML view calls the same tools through its bridge, so a click runs the same authorization and confirmation. A client without app views keeps the structured results.

## See also

- How-to: [Connect an MCP client](connect-clients.md)
- How-to: [Serve an MCP server](../rust/integrations/mcp-server.md)
- How-to: [Manage client access](../rust/integrations/access.md)
- Testing: [Test the MCP server](../rust/testing/mcp.md)
