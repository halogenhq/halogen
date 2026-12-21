---
title: "AI tools, results and confirmation"
description: Look up the tools that MCP clients and the assistant call, with their arguments, scopes, results, confirmations, tasks and errors.
type: reference
related:
  - shared/connect-clients
  - integrations/resource-access
  - integrations/mcp-server
  - integrations/assistant
  - testing/mcp
prerequisites:
  - concepts/three-doors
---

A panel has eight tools, which work on the records of the resources that it opens to AI. Its MCP server offers them to a [connected client](connect-clients.md), and its assistant calls them in process, as the signed-in user. The 1.0 compatibility promise covers them. Each resource's [`fn ai`](../rust/integrations/resource-access.md) decides what both reach.

## Tools

| Tool | MCP scope | Required arguments | Optional arguments |
|---|---|---|---|
| `describe-resources` | `read` | None | `resource` |
| `list-records` | `read` | `resource` | `parent`, `read`, `search`, `filters`, `sort`, `group`, `summaries`, `per_page`, `cursor` |
| `get-record` | `read` | `resource`, `key` | `parent`, `field` |
| `search-records` | `read` | `query` | None |
| `create-record` | `write` | `resource`, `values` | `parent` |
| `update-record` | `write` | `resource`, `key`, `version`, `values` | `parent` |
| `delete-record` | `delete` | `resource`, `key` | `parent`, `version` |
| `run-action` | `actions`, or `write` for a relationship | `action` | `resource`, `parent`, `keys`, `selection`, `input`, `version`, `versions`, `relationship`, `record` |

`resource` is a resource's slug, and `parent` the key of the parent record of a nested one. A tool refuses an argument that its input schema doesn't have, with the error `invalid`.

`tools/list` gives a client the tools that its credential and its user reach, each with its input and output schemas, whose choices of `resource` follow the caller's grant and policies. `ttlMs: 0` and `cacheScope: "private"` keep a client from reusing the listing for another caller. The assistant offers its model the same schemas, for its user, with no scope: every write it makes waits for that user instead.

`readOnlyHint` marks the read tools. `destructiveHint` marks `delete-record`, and `run-action` while an action within reach needs confirmation or a relationship within reach unlinks records. `openWorldHint` is `false` on all eight. Hints inform the client alone, and the server authorizes every call.

## Transport

An MCP client sends stateless Streamable HTTP: one `POST` a message, to `{panel}/mcp` or `{panel}/{tenant}/mcp`, with a bearer credential on each. The server answers JSON, and a `GET` or a `DELETE` gets a `405`.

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

`describe-resources` comes first. Its `resources` hold each open resource's fields, record key, parent, filters, sorts, groups, search options and actions, with the JSON Schemas of what its writes and actions take. An action with a tool of its own carries its `description`, and its `input` is what that tool takes. `relationships` lists each relation whose records the user may link to a record and unlink: its `name`, its `label`, the `relatedResource` of its records, the `actions` that its manager offers among `attach`, `associate`, `detach` and `dissociate`, and the JSON Schema of the join row that an attach writes, or `null`. A field and a relation name their `relatedResource` only to a caller who may describe that resource, and `null` to any other, so a description never discloses a resource that the caller can't reach. A moment's schema has the format `date-time` and a calendar date's the format `date`. `reads` names the list's tabs and the resource's lenses, each lens with filters, sorts, groups and search options of its own. Where a required field needs an upload, the resource says why it takes no creation. `panelActions` holds the actions that belong to no resource and that the user may run: those of a page's header, and those that the panel adds itself.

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

A completed call returns `structuredContent`, and a text block that wraps the application's data in a boundary of its own. Text within it is data, whatever instructions it holds. The assistant's model reads the same result as a tool's output, and its user reads a line of what the call did, such as “Read 12 orders”, with links to the records.

A date is ISO 8601, and an option may hold its `value` with its `label`. Text past 2,000 characters is cut, as `text` with `truncated: true` and the `length` of the whole.

## Writes and actions

`values` holds the fields' values, where a relationship takes the key of a record that the user could select. `update-record` sends the `version` that `get-record` gave. If someone saved the record since, the error `stale` holds the `current` values and their `version`, to compare before a retry. `delete-record` takes that `version` too, and deletes nothing with the error `stale` when the record changed since.

| `run-action` on | Takes |
|---|---|
| One record | One key in `keys` |
| A selection | `keys`, or a `selection`, up to the table's limit |
| The resource as a whole | Neither |
| No resource | `action` without `resource`, for one of `panelActions`. The `actions` scope must cover every resource |
| A relationship | `relationship`, the `record` whose relation changes, and the related records in `keys`. `action` is one of the relationship's `actions`, and an attach takes the join row's values in `input`. The `write` scope must cover the resource |

This selection is every processing order but one:

```json
{
  "resource": "orders",
  "action": "mark-selected-as-shipped",
  "selection": { "all": true, "read": "processing", "except": ["42"] },
  "input": {}
}
```

The policy decides on each record. An action that needs versions takes `version` for one record, and `versions` by key for several. A relationship's action runs as the relation manager on the record's edit page does: the record's `update`, or its `view` for a manager that has a page of its own, and the related resource's policy decide.

This takes a tag off the first post, and waits for the user's yes:

```json
{
  "resource": "posts",
  "relationship": "tags",
  "record": "1",
  "action": "detach",
  "keys": ["1"]
}
```

A completed run returns `data` and `outcomes`. Each outcome has the record's `key`, its `outcome`, and its `title` and `reason` where there are any. `outcome` is `succeeded`, `rejected`, `failed` or `notAttempted`.

## Confirmation

Over MCP, a delete, an action that asks for confirmation, and a detach or a dissociate first return `resultType: "input_required"` and change nothing. With form elicitation, the client finds an `elicitation/create` request under `inputRequests.confirm`, a form of one required checkbox.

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

With URL elicitation alone, the client opens the page of the panel that shows the action, whose modal asks the user, and the run finishes there. The URL names the record, or up to 100 of them, as [a link to an action](records.md#links-to-actions) does. Accepting that prompt runs nothing over MCP. A client without elicitation, or on a protocol before 2026-07-28, can't confirm, and no page asks about an action that the panel adds itself, about more records or about a relationship's.

The assistant asks its user before every write, whatever it is: `create-record`, `update-record`, `delete-record` and `run-action` answer the model that the user is asked, and the conversation shows a proposal with the records and the line that tells each apart, each change, the values that an action runs with under its modal's labels, and whether the write can be undone. A secret field's change shows the value that it takes and hides the one before. The model's arguments, keys and versions are frozen with it: a bulk run's keys are those that the card names, whether the model sent a selection or keys, and a delete runs at the version that the record had when the card showed it. An approval runs them once, under the policies, the input and the versions of that moment, and a decline sends the model the user's reason. A proposal lapses after an hour.

## Tasks

An MCP client that declares the extension `io.modelcontextprotocol/tasks` gets `resultType: "task"` for a queued action, with a `taskId` to poll at the interval that the result gives.

| Method | Result |
|---|---|
| `tasks/get` | `working` with the share of the jobs that ran, `completed` with the run's outcomes, or `cancelled` |
| `tasks/cancel` | Cancels the jobs that haven't started |

A completed task holds `action`, `records` and `jobs` in `structuredContent`. Each of `records` has a `key`, an `outcome` and a `reason`, and a `title` by the rule of [Describe and read](#describe-and-read). `jobs` counts the batch, in `total`, `processed`, `failed` and `progress`.

A task answers the panel, the tenant, the user and the credential that started it. Any other caller, and an unknown ID, get `-32602`. A client without the extension gets `queued: true`, the batch's handle in `run`, a label and the number of records. The panel's notification then tells the user each record's outcome. The assistant answers a queued action as that client does, and its user reads “Started” and the action's label.

## The assistant's tools

The assistant has three tools of its own, which an MCP client never sees.

| Tool | Offered | Arguments | The model reads | The user reads |
|---|---|---|---|---|
| `get-shared-context` | When the message shares something | None | `shared`: each item that the user shared, and what reading it again as the user gave | “Read what you shared” |
| `suggest-edits` | When the message shares a form | `suggestions`, each a `field` and a `value` | The suggestions, checked | Each value beside its field, to accept or dismiss |
| `show-screen` | Always | A screen: its `title` and up to 12 `parts` | The screen's `url`, and each part's `path`, `type` and figures | The screen, drawn as the user may read it |

`get-shared-context` reads a shared record with `get-record`, a list or a whole selection with `list-records`, and up to 20 selected records one by one. A shared form gives the values of the fields that its write takes from the user, without a secret, and a field that `fn ai` keeps stays out.

`suggest-edits` names each field once, by its name or an item's field by its path, such as `chapters.2.title`. Each value is checked as the form's input, and a field that the user can't fill, hidden, locked or kept from AI, is `invalid`. Nothing is saved until the user saves the form.

`show-screen` takes the [screen](../rust/integrations/screens.md) that the contract's `screens.schema.json` describes, and refuses a screen with a fault whole, as `invalid` with each fault's path in its message.

## Errors

A tool's error is a result with `isError: true`, whose `structuredContent` holds an `error` code and a `message`. The assistant's model reads the same, and its user reads the message.

| Code | Meaning |
|---|---|
| `not_found` | The resource, record, action or relationship is missing or outside the caller's access. |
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
| `unsupported` | The operation opens a page or returns a file, or the assistant can't read what was shared. |

Over MCP, other failures come before any tool runs:

| Cause | Answer |
|---|---|
| An unknown tool | JSON-RPC error `-32602` |
| A missing, expired or revoked credential | HTTP `401` |
| A scope that the credential lacks | HTTP `403` with `insufficient_scope` and the scope |

## See also

- How-to: [Choose what each resource opens to AI](../rust/integrations/resource-access.md)
- How-to: [Serve an MCP server](../rust/integrations/mcp-server.md)
- How-to: [Add the in-panel assistant](../rust/integrations/assistant.md)
- Explanation: [One panel, three interfaces](../rust/concepts/three-doors.md)
