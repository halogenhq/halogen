---
title: One panel, three interfaces
description: Compare how a Go panel's pages, AI tools and HTTP API authenticate, select records, confirm writes and handle conflicting updates.
type: explanation
related:
  - integrations/resource-access
  - integrations/assistant
  - integrations/http-api
  - integrations/access
  - concepts/writes
prerequisites:
  - users-and-access/authorization
---

A member of staff can ship an order from its page, ask the panel's assistant to ship it, have an AI client such as Claude ship it, or run a warehouse script that ships it. Each request reaches the same resource. When its policy allows shipping only while an order is open, every one of them meets that rule, because all of them run the resource's own handlers.

## Three interfaces, one resource

The pages serve people. The AI tools serve models, in two places: the [assistant](../integrations/assistant.md) inside the panel and MCP clients outside it. The HTTP API serves scripts.

| | Pages | Assistant | MCP server | HTTP API |
|---|---|---|---|---|
| Client | A user in the browser | A model, for the user beside it | An AI client, for its user | A script, for its user |
| Example path | `/admin/orders` | `/admin/assistant/conversations` | `POST /admin/mcp` | `/admin/api/orders` |
| Credential | The browser's session | The browser's session | A personal access token or an OAuth access token | A personal access token or an OAuth access token |
| Declaration | Registered pages | `AI` | `AI` | `API` |
| What a resource opens by default | Its registered pages | Its reads | Its reads | Nothing |
| Answer | Pages, field errors and toasts | A streamed answer, with proposals, suggested edits and screens | Structured tool results and errors | JSON, entity tags and problem details |

The assistant and an MCP client call the same [tools](../../shared/ai-tools.md), such as `list-records` and `run-action`. The assistant has three more of its own: `get-shared-context` reads what the user shared from the page, `suggest-edits` fills a shared form for the user to accept, and `show-screen` composes a [screen](../integrations/screens.md) that a query fills for each viewer. The [assistant protocol](../../shared/assistant-protocol.md) carries its answer to the browser.

The MCP server runs on the official [Go SDK](https://github.com/modelcontextprotocol/go-sdk). The [local MCP server for coding agents](../getting-started/coding-agents.md) is another server: it inspects the application over standard input and output, and has no record operations.

A panel with `WithoutUI` serves the MCP server, the API or both, with no browser pages, login or assets. In a [panel with tenants](../../users-and-access/tenancy.md), the tenant's segment selects the records, as in `/admin/north-shop/mcp` and `/admin/north-shop/api`, and each request checks that the user belongs to the tenant.

## Independent access declarations

Models and scripts need different things, so each has its own declaration on the resource. Suppose a model should ship one order at a time, while the warehouse script ships a selection. The orders' `AI` function returns `ai.NewReadAccess().Action[MarkAsShipped]()`, and their `API` function returns `api.NewReadAccess().BulkAction[MarkSelectedAsShipped]()`.

The assistant and MCP clients then get the record action, and the script the bulk action. Each action must already belong to the resource, which `Register` checks. Opening an operation to one interface opens nothing to the other, so `ai.NewAccess()` closes the resource to every model while the script keeps working. [Choose what each resource opens to AI](../integrations/resource-access.md) covers `AI`.

The API's declaration also takes a [representation and an input](../integrations/http-api.md#shape-what-scripts-read-and-write) of your own, with `Representation` and `Input`: a type that the API answers with and one that it reads a write from, in place of the View page's fields and the form's.

## Effective permissions

Every request runs as one user, and three checks decide what it does:

1. The declaration for its interface opens the operation.
2. A token's grant holds the scope of the operation on this resource: `read`, `write`, `delete` or `actions`. The assistant has no token: it holds every scope, and acts in the user's session.
3. The user's [policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes) allow the request.

The user also passes the panel's own access check, as on a page. A grant that lacks the scope answers `403 insufficient_scope`, and a record outside the user's scope looks missing. A wider grant can't widen the user's policy, no model has an account of its own, and a [token limited to some tenants](../integrations/access.md#limit-a-token-to-some-tenants) finds the others missing.

`WithoutFields` keeps a column from both AI interfaces, an admin's included, as `WithoutFields(&o.Notes)`. Keeping an order's notes out also rules out filtering, searching and sorting by them, since the matching orders would tell what the notes hold. Keeping a foreign key out keeps its relationship out as well.

## Confirmation and stale writes

Consent to use a tool and the approval of one change are separate decisions. A token may allow deletes while the server still asks its user about each one.

| Situation | Pages | Assistant | MCP server | HTTP API |
|---|---|---|---|---|
| A write | The user submits it. | The user approves the proposal, within an hour. | It runs, but a destructive one. | The request runs it. |
| A destructive action | The user confirms in a modal. | As any write. | The client asks its user to confirm this call, once, within five minutes. | The request itself confirms the operation. |
| A conflicting update | The form shows the conflict. | The approved call fails, and the model reads `stale`. | The error `stale` returns the current values and their version. | A `412` returns the current record and its `ETag`. |
| An update without its version | The form sends it. | `update-record` requires `version`. | `update-record` requires `version`. | A missing `If-Match` answers `428`. |

A proposal freezes the records and the values that it writes, and the user reads them in the panel's words before approving. An action that the user approved shows its toast in the answer, with its **Undo** where the action offers one.

After a conflict, read the changes before deciding whether the update still makes sense. A write that goes through runs the resource's validation, transaction and hooks. Its [write event](../reference/events.md#write-events) carries its origin, so the activity log tells a change through the assistant from one through an AI client or a script.

## Why it works this way

A rule about orders belongs to the order resource. When every client runs the resource's handlers, a team that adds a client adds no second copy of its validation, scope and policy, and a change to the policy reaches every client at once.

Each interface describes those handlers in its client's terms. A model discovers a few tools and asks for a resource's schema when it needs one. A script uses resource URLs, HTTP preconditions and the OpenAPI document. A person sees forms, confirmation dialogs and toasts. The assistant puts the person and the model on one page: the model proposes, and the person decides.

Filament 6 serves a panel to the browser alone, and its documentation of AI covers coding agents through Laravel Boost. Halogen opens the resources themselves to models and scripts, so the assistant, an AI client and a script inherit the rules that the panel's pages keep.

## See also

- How-to: [Choose what each resource opens to AI](../integrations/resource-access.md)
- How-to: [Add the in-panel assistant](../integrations/assistant.md)
- How-to: [Serve an HTTP API](../integrations/http-api.md)
- Reference: [AI tools, results and confirmation](../../shared/ai-tools.md)
- Explanation: [The life of a write](writes.md)
