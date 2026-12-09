---
title: MCP tools
description: The resource tools and composed views of a panel's MCP server, with their inputs, results, errors, confirmation and tasks.
type: reference
related:
  - ai-and-apis/mcp-server
  - ai-and-apis/connect-clients
  - ai-and-apis/access
  - testing/ai-and-api
prerequisites:
  - ai-and-apis
roadmap: [P55]
---

A panel's MCP server offers the same eight resource tools whatever its resources; `describe-resources` tells a model each resource's fields, filters and actions when it needs them.

| Tool | Scope | Does | Annotations |
|---|---|---|---|
| [`describe-resources`](#describe-resources) | `read` | The resources the credential reaches, and their shape | `readOnlyHint` |
| [`list-records`](#list-records) | `read` | A page of a resource's list | `readOnlyHint` |
| [`get-record`](#get-record) | `read` | One record, as its View page shows it | `readOnlyHint` |
| [`search-records`](#search-records) | `read` | The global search across resources | `readOnlyHint` |
| [`create-record`](#create-record) | `write` | Creates a record through the resource's create | |
| [`update-record`](#update-record) | `write` | Updates a record through the resource's update | |
| [`delete-record`](#delete-record) | `delete` | Deletes a record, after the user confirms | `destructiveHint` |
| [`run-action`](#run-action) | `actions` | Runs an action on a record, a selection or none | `destructiveHint` on a destructive action |
| [`render-view`](#render-view) | `read` | Resolves a composed screen from the panel's catalog | |

Every tool carries `openWorldHint: false`. `run-action` is neither read-only nor idempotent. `tools/list` holds only the tools the credential's scopes and the user's policies allow, in a fixed order. A resource whose [`McpAccess`](mcp-server.md#choose-what-each-resource-exposes) doesn't open a tool is unknown to that tool, and a resource whose `McpAccess` is `none()` is unknown to every tool.

## Transport

The endpoint is `POST {panel}/mcp`. It supports `server/discover` and the initialize-based protocol versions the SDK serves. `GET` and `DELETE` answer `405`. Every result carries `resultType`; list responses carry `ttlMs` and `cacheScope: private`.

The server checks `MCP-Protocol-Version`, `Mcp-Method` and `Mcp-Name` against the request body. A mismatch answers HTTP `400` with protocol error `-32020`. Authentication failures remain HTTP errors, as described below.

## Results

Every result carries `structuredContent` that matches the tool's output schema, and a text block holding the same JSON inside a block marked as untrusted data from the application. Dates are ISO 8601, and an enum carries its value and its label:

```json
{ "status": { "value": "pending", "label": "Pending" } }
```

A text value longer than 2,000 characters is cut, with `truncated: true` beside it; `get-record` can read one field whole. A list's page holds at most 50 rows.

## Errors

A failure the model can correct is a tool error, `isError: true`, with a message that names what to change. These come back as tool errors:

| Cause | Response |
|---|---|
| A record outside the user's scope or policy | Not found, as the panel's `404` |
| A field's validation | Each field with its validation message |
| A stale version token | The record changed since it was read, with the current values the user may see |
| A rate limit | When to retry |
| A declined confirmation | `cancelled by the user` |

A credential without the scope a tool needs gets `403` with `error="insufficient_scope"` and that scope, at the HTTP level, so the client can ask the user for it. An expired or revoked credential gets `401`.

## `describe-resources`

The resources the credential reaches, each with its label, its description from `McpAccess::description`, its key and title attribute, and which tools apply to it.

| Input | Type | Notes |
|---|---|---|
| `resource` | slug | Optional: describe one resource |

Each resource lists its fields, with name, label, the value's JSON Schema, the options of an enum and the related resource of a relationship; its filters and their values' schemas; its sortable columns; its search; and its actions with their input schemas. The schemas are JSON Schema 2020-12, generated from the typed builders. A field kept out by `without_fields` is absent. When the resource's form requires a field that a client can't fill, such as an upload, `create-record` doesn't apply, and the resource says why.

## `list-records`

A page of a resource's list: the table's query through the resource's scope, with the table's own filters, sorts and search.

| Input | Type | Notes |
|---|---|---|
| `resource` | slug | Required |
| `search` | text | The table's search |
| `filters` | object | By filter name, as `{ "status": "pending" }` |
| `sort` | text | A sortable column, `-` first for descending, as `-placed_at` |
| `read` | text | A list tab or a lens, by name |
| `group` | text | One of the table's groupings |
| `summaries` | boolean | Adds the table's summaries |
| `cursor` | text | The `next` of the previous page |
| `per_page` | integer | Up to 50 |
| `parent` | key | A nested resource's parent; required for one |

The result holds the rows of the table's projection, narrowed by `visible_to` and `without_fields`, the count as the table counts it, and a `next` cursor. With `group` and `summaries`, it holds the group boundaries and each summary with its scope. A cursor is a signed handle bound to the user, never a credential, and is refused for anyone else.

## `get-record`

One record, as its View page shows it to the user.

| Input | Type | Notes |
|---|---|---|
| `resource` | slug | Required |
| `key` | key | Required: the record's route key, as an order's number |
| `parent` | key | A nested resource's parent |

The result holds the View page's projection, its relationship entries as links to `get-record` on the related resource, and the record's version token for a later `update-record` or action.

## `search-records`

The panel's global search over the resources the credential reaches.

| Input | Type | Notes |
|---|---|---|
| `query` | text | Required |

Each result names its resource and key, for a `get-record` to follow.

## `create-record`

Creates a record through the resource's own create: authorization, the form's validation, the transaction and hooks, the write events and the log. Offered for a resource whose `McpAccess` calls `create()`.

| Input | Type | Notes |
|---|---|---|
| `resource` | slug | Required |
| `input` | object | The fields' values, each by its input schema |
| `parent` | key | A nested resource's parent |

A relationship takes the related record's key, checked against the options the user may pick. Uploads and an editor's attachments aren't offered.

## `update-record`

Updates a record through the resource's own update. Offered for a resource whose `McpAccess` calls `update()`.

| Input | Type | Notes |
|---|---|---|
| `resource` | slug | Required |
| `key` | key | Required |
| `version` | text | Required: the token `get-record` returned |
| `input` | object | The fields to change |
| `parent` | key | A nested resource's parent |

A stale `version` writes nothing and answers the current values the user may see, so the model reads again before it writes.

## `delete-record`

Deletes a record through the resource's own destroy, after the user confirms. Offered for a resource whose `McpAccess` calls `delete()`.

| Input | Type | Notes |
|---|---|---|
| `resource` | slug | Required |
| `key` | key | Required |
| `parent` | key | A nested resource's parent |

## `run-action`

Runs an action that the resource's `McpAccess` names: a record action on one key, a bulk action on a selection, or a resource action on none. Without `resource`, it runs an action that `Mcp::action::<A>()` exposes.

| Input | Type | Notes |
|---|---|---|
| `resource` | slug | Optional for a panel action |
| `action` | text | The action's name, as `mark-as-shipped` |
| `keys` | keys | The records, for a record or bulk action |
| `selection` | object | `{ "keys": [..] }`, or `{ "all": true, "filters": {..}, "search": "..", "except": [..] }` |
| `input` | object | The action's input, validated as in its modal |
| `relationship` | text | A relation manager's relationship, for attach and detach |
| `parent` | key | A nested resource's parent, or the relation manager's owner |

A bulk run reaches at most the action's cap of records. Each record is authorized as in the panel, and the result holds each record's outcome and the action's data, not the toast's words. An action with `requires_version()` also needs each record's version token from `get-record`. A stale version runs nothing and answers the current values.

## `render-view`

Composes a screen under the `read` scope. Its input is the composition's JSON Schema: a title and a tree of declared layout, stat, chart, table, record-view and Markdown parts. [Open a composed screen](assistant.md#open-a-composed-screen) lists the catalog, query options and resolution checks. The tool returns the resolved screen with an MCP App view. An invalid resource, column, filter or aggregate produces an error at its JSON path.

## Interactive MCP App views

`list-records`, `get-record` and `render-view` point to one view resource, `ui://halogen/{panel}/view`, through `_meta.ui.resourceUri`. Its media type is `text/html;profile=mcp-app`. Record data stays in `structuredContent`, where the model reads it. The schema for the table, infolist or screen travels in `_meta`, which only the view reads.

In an AI client that displays MCP Apps, the user pages, sorts and filters the table, opens a record, edits its form or runs an action inside the view. Those controls call the same tools through the MCP Apps bridge's `tools/call`. A delete still requires confirmation: the server applies the same authorization and confirmation to a click as to a model's call.

The view follows the client's light or dark mode and available size through `ui/initialize` and `host-context-changed`. Any resources it loads come from the panel's own origin, declared in `_meta.ui.csp.resourceDomains`; it declares no other domain. Clients that read tool results without displaying the view still receive the records in `structuredContent`.

## Confirmation

`delete-record`, and `run-action` on an action whose definition calls `requires_confirmation()` or `destructive()`, first answer `resultType: "input_required"` with a form elicitation and a `requestState`. The form holds a message that names what will change, such as "Delete 3 orders: #10263, #10264, #10270", and one boolean for the user's answer.

The `requestState` is signed with the application key, bound to the user, the tool and its arguments, and valid for five minutes. Only the call retried with the same arguments, the state and the user's acceptance runs. A forged or expired state, or one sent with other arguments, is refused, and a declined or cancelled answer ends the call. A client that can't show a form gets a link to the panel's own confirmation modal, where the action runs; a client that can do neither is refused.

## Tasks

`run-action` on a [queued action](../actions/queued-actions.md) answers a task when the client speaks MCP's tasks extension (`io.modelcontextprotocol/tasks`): `tasks/get` reports the batch's progress, and `tasks/cancel` cancels it. A client without the extension gets the batch's handle at once, and the user's panel notification tells them when it ends.

## Testing

`app.halogen().mcp(&user)` calls the tools as a client does, with assertions on results, tool errors, confirmation and tasks:

```rust,ignore {title="tests/mcp.rs"}
app.halogen()
    .mcp(&admin)
    .scopes([Scope::Read, Scope::Delete])
    .tool(Tool::DeleteRecord, json!({ "resource": "orders", "key": order.number }))
    .await
    .assert_input_required()
    .accept()
    .await
    .assert_ok();
```

See [Test the MCP server, the API and the assistant](../testing/ai-and-api.md).

## See also

- Guide: [Serve an MCP server](mcp-server.md)
- Guide: [Connect Claude, ChatGPT and VS Code](connect-clients.md)
- Guide: [Give AI clients access](access.md)
- Testing: [Test the MCP server, the API and the assistant](../testing/ai-and-api.md)
