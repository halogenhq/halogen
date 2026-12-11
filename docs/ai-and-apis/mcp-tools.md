---
title: MCP tools
description: Look up MCP tools, their inputs and results, transport errors, interactive views, destructive-operation confirmation and queued tasks.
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

The MCP server exposes eight resource tools and `render-view`, filtered by credential scopes, resource exposure and user policies.

| Tool | Scope | Operation | Annotation |
|---|---|---|---|
| [`describe-resources`](#describe-resources) | `read` | Describe reachable resource shapes | `readOnlyHint` |
| [`list-records`](#list-records) | `read` | Read a page of a resource table | `readOnlyHint` |
| [`get-record`](#get-record) | `read` | Read one record's View projection | `readOnlyHint` |
| [`search-records`](#search-records) | `read` | Run global search | `readOnlyHint` |
| [`create-record`](#create-record) | `write` | Create through the resource | |
| [`update-record`](#update-record) | `write` | Update through the resource | |
| [`delete-record`](#delete-record) | `delete` | Delete after confirmation | `destructiveHint` |
| [`run-action`](#run-action) | `actions` | Run an exposed action | `destructiveHint` for destructive actions |
| [`render-view`](#render-view) | `read` | Resolve a composed screen | |

`tools/list` returns allowed tools in a fixed order. All tools carry `openWorldHint: false`; `run-action` is neither read-only nor idempotent. [`McpAccess`](mcp-server.md#choose-what-each-resource-exposes) decides which resources each tool recognizes. `McpAccess::none()` hides a resource from all tools.

## Transport

Send calls to `POST {panel}/mcp`. The transport supports `server/discover` and the SDK's initialize-based protocol versions. `GET` and `DELETE` receive `405`.

Results carry `resultType`. List responses include `ttlMs` and `cacheScope: private`. The server checks `MCP-Protocol-Version`, `Mcp-Method` and `Mcp-Name` against the request body. A mismatch receives HTTP `400` with protocol error `-32020`.

## Results

A tool returns `structuredContent` matching its output schema and a text block containing the same JSON, marked as untrusted application data. Dates use ISO 8601. Enums include their stored value and display label:

```json
{ "status": { "value": "pending", "label": "Pending" } }
```

List pages contain at most 50 rows. Text values exceeding 2,000 characters are truncated and marked `truncated: true`. A targeted `get-record` read can retrieve a field's full text.

## Errors

Correctable call failures use `isError: true` and a message explaining the correction:

| Failure | Tool error |
|---|---|
| Record outside the user's query scope or policy | Not found, matching panel `404` behavior |
| Invalid input | Field validation messages |
| Stale version | Conflict with the current values visible to the user |
| Rate limit exceeded | Retry timing |
| Confirmation declined or cancelled | `cancelled by the user` |

Credential failures use HTTP responses. Expired or revoked credentials receive `401`. A missing scope receives `403` with `error="insufficient_scope"` and the required scope, allowing the client to request a wider grant.

## `describe-resources`

Returns reachable resources and their operation schemas.

| Input | Type | Required | Meaning |
|---|---|---|---|
| `resource` | Slug | No | Restrict the description to one resource |

Each resource includes its label, `McpAccess::description`, key, title attribute and available tools. The description lists fields with names, labels, JSON Schemas, enum options and related resources; filters with value schemas; sortable columns; search; and actions with input schemas.

Schemas use JSON Schema 2020-12 generated from typed builders. Excluded fields are absent. If a required form field cannot be supplied by a client, such as an upload, the description explains why creation is unavailable.

## `list-records`

Reads the resource's scoped table query with its declared filters, sorts and search.

| Input | Type | Meaning |
|---|---|---|
| `resource` | Slug | Required resource |
| `search` | Text | Table search |
| `filters` | Object | Named filters, such as `{ "status": "pending" }` |
| `sort` | Text | Sortable column, with `-` for descending, such as `-placed_at` |
| `read` | Text | Named list tab or lens |
| `group` | Text | Declared table grouping |
| `summaries` | Boolean | Include table summaries |
| `cursor` | Text | The preceding response's `next` handle |
| `per_page` | Integer | Page size, at most 50 |
| `parent` | Key | Required for a nested resource |

Rows use the table's projection, narrowed by `visible_for` and `without_fields`. The result includes the table's count mode and a `next` cursor. Requested groups include boundaries; summaries include their scope. Cursors are signed handles bound to the user, rather than credentials, and another user cannot use them.

## `get-record`

Reads one record through its View projection.

| Input | Type | Meaning |
|---|---|---|
| `resource` | Slug | Required resource |
| `key` | Key | Required route key, such as an order number |
| `parent` | Key | Required for a nested resource |

The response includes visible relationship entries as links to related `get-record` calls and a version token for later updates or versioned actions.

## `search-records`

Runs global search across reachable resources.

| Input | Type | Meaning |
|---|---|---|
| `query` | Text | Required search text |

Each match identifies its resource and key for a subsequent record read.

## `create-record`

Creates through the resource's `store` path when `McpAccess::create()` permits it. The path runs authorization, form validation, transactions, hooks, write events and logging.

| Input | Type | Meaning |
|---|---|---|
| `resource` | Slug | Required resource |
| `input` | Object | Values matching the fields' input schemas |
| `parent` | Key | Required for a nested resource |

Relationship values are related-record keys checked against allowed options. Uploads and editor attachments are not offered as inputs.

## `update-record`

Updates through the resource's `update` path when `McpAccess::update()` permits it, with the same validation and write checks as creation.

| Input | Type | Meaning |
|---|---|---|
| `resource` | Slug | Required resource |
| `key` | Key | Required record key |
| `version` | Text | Required version from `get-record` |
| `input` | Object | Fields to change |
| `parent` | Key | Required for a nested resource |

A stale version leaves the record untouched and returns its visible current values, so the client can read again before proposing another update.

## `delete-record`

Deletes through the resource's `destroy` path when `McpAccess::delete()` permits it. Execution requires the confirmation flow below.

| Input | Type | Meaning |
|---|---|---|
| `resource` | Slug | Required resource |
| `key` | Key | Required record key |
| `parent` | Key | Required for a nested resource |

## `run-action`

Runs an action named in resource exposure. A record action targets one key, a bulk action targets a selection, and a resource action needs no record. Omit `resource` to invoke a panel action exposed by `Mcp::action::<A>()`.

| Input | Type | Meaning |
|---|---|---|
| `resource` | Slug | Resource, omitted for panel actions |
| `action` | Text | Required wire name, such as `mark-as-shipped` |
| `keys` | Keys | Target records |
| `selection` | Object | Explicit keys or all matches with exclusions |
| `input` | Object | Typed action input, validated as in the modal |
| `relationship` | Text | Relation manager's relationship for attach or detach |
| `parent` | Key | Nested parent or relation-manager owner |

A selection is `{ "keys": [..] }` or `{ "all": true, "filters": {..}, "search": "..", "except": [..] }`. Bulk execution respects the action's processing cap and authorizes each record. Results contain per-record outcomes and action data, rather than toast text.

An action declaring `requires_version()` needs each record's version from `get-record`. Stale versions prevent execution and return visible current values, including when confirmation was accepted.

## `render-view`

Resolves a composition under `read`. Its input schema describes a title and a tree of declared layout, stat, chart, table, record-view and Markdown parts. [Open a composed screen](assistant.md#open-a-composed-screen) lists the catalog and query rules.

The response contains the resolved screen and an MCP App view. Invalid resources, columns, filters or aggregates return errors identifying their JSON paths.

## MCP App views

`list-records`, `get-record` and `render-view` reference `ui://halogen/{panel}/view` through `_meta.ui.resourceUri`. This shared resource has media type `text/html;profile=mcp-app`. Records remain in `structuredContent` for the model, while table, infolist or screen schemas travel in view-only `_meta`.

Clients displaying MCP Apps let users page, sort, filter, open records, edit forms and run actions inside the view. Controls invoke the same tools through the bridge's `tools/call`. Authorization and confirmation apply to clicks as they do to model calls.

`ui/initialize` and `host-context-changed` supply the client's theme and available size. External resources load only from the panel's origin, declared in `_meta.ui.csp.resourceDomains`. Clients without view support can still read `structuredContent`.

## Confirmation

A delete, or an action declaring `requires_confirmation()` or `destructive()`, first returns `resultType: "input_required"`. The form elicitation names the proposed change and records a boolean answer, accompanied by `requestState`.

The state is signed with the application key and binds the user, tool and arguments for five minutes. Acceptance requires a retry with that state and the same arguments. Forged, expired or mismatched states are refused; declining or cancelling produces the cancellation tool error.

A client without form elicitation receives a link to the panel's confirmation modal, where the action runs. A client supporting neither mechanism is refused.

## Tasks

A [queued action](../actions/queued-actions.md) returns a task when the client supports `io.modelcontextprotocol/tasks`. `tasks/get` reports batch progress and `tasks/cancel` cancels it. Other clients receive a batch handle immediately and rely on the panel notification for completion.

## Testing

Use the test client to call tools with explicit scopes and exercise confirmation:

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

The client also asserts structured results, tool errors and tasks. [Test the MCP server, the API and the assistant](../testing/ai-and-api.md) covers those assertions.

## See also

- Guide: [Serve an MCP server](mcp-server.md)
- Guide: [Connect Claude, ChatGPT and VS Code](connect-clients.md)
- Guide: [Give AI clients access](access.md)
- Testing: [Test the MCP server, the API and the assistant](../testing/ai-and-api.md)
