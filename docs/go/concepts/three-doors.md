---
title: One panel, three interfaces
description: Compare how a Go panel's pages, MCP tools and HTTP API authenticate, select records, confirm actions and handle conflicting updates.
type: explanation
related:
  - integrations/mcp-server
  - integrations/http-api
  - integrations/access
  - concepts/writes
prerequisites:
  - concepts/authorization
---

A member of staff can ship an order from its page, ask an AI client such as Claude to ship it, or run a warehouse script that ships it. Each request reaches the same resource. When its policy allows shipping only while an order is open, all three clients meet that rule, because all three run the resource's own handlers.

## Three clients, one resource

| | Pages | MCP server | HTTP API |
|---|---|---|---|
| Client | A panel user in the browser | An AI client acting for a user | A script acting for a user |
| Example path | `/admin/orders` | `POST /admin/mcp` | `/admin/api/orders` |
| Credential | The browser's session | A personal access token or an OAuth access token | A personal access token or an OAuth access token |
| What a resource opens by default | Its registered pages | Its reads | Nothing |
| Answer | Pages, field errors and toasts | Structured tool results and errors | JSON, entity tags and problem details |

The MCP server runs on the official [Go SDK](https://github.com/modelcontextprotocol/go-sdk). The [local MCP server for coding agents](../getting-started/coding-agents.md) is another server: it inspects the application over standard input and output, and has no record operations.

A panel with `WithoutUI` serves the MCP server, the API or both, with no browser pages, login or assets. In a [panel with tenants](../tenancy/index.md), the tenant's segment selects the records, as in `/admin/north-shop/mcp` and `/admin/north-shop/api`, and each request checks that the user belongs to the tenant.

## Independent access declarations

Each interface has its own declaration on the resource, since an AI client and a script need different things. Suppose the AI client should ship one order at a time, while the warehouse script ships a selection. The orders' `AI` function returns `ai.NewReadAccess().Action[MarkAsShipped]()`, and their `API` function returns `api.NewReadAccess().BulkAction[MarkSelectedAsShipped]()`.

That gives the AI client the record action and the script the bulk action. Each action must already belong to the resource, which the boot checks. Opening an operation to one interface opens nothing to the other, so `ai.NewAccess()` closes the resource to AI clients while the script keeps working.

The API's declaration also takes a [representation and an input](../integrations/http-api.md#shape-what-scripts-read-and-write) of your own, with `Representation` and `Input`: a type that the API answers with and one that it reads a write from, in place of the View page's fields and the form's.

## Effective permissions

For a client with a bearer credential, the panel checks three things:

1. The interface's declaration opens the operation.
2. The credential grants the scope of the operation on this resource.
3. The user's [policies and record scopes](authorization.md) allow the request.

The user also passes the panel's own access check, as on a page. A grant that lacks the scope answers `403 insufficient_scope`, and a record outside the user's scope looks missing. A wider grant can't widen the user's policy, and a [token limited to some tenants](../integrations/access.md#limit-a-token-to-some-tenants) finds the others missing.

A declaration keeps columns out with `WithoutFields`, as `WithoutFields(&o.Notes)`. Keeping an order's notes out also rules out filtering, searching and sorting by them, since the matching orders would tell what the notes hold. Keeping a foreign key out keeps its relationship out as well.

## Confirmation and stale writes

Consent to use a tool and confirmation of one change are separate decisions. A token may allow deletes while the server still asks the user to approve each delete.

| Situation | Pages | MCP server | HTTP API |
|---|---|---|---|
| A destructive action | The user confirms in a modal. | The server has the client ask its user to confirm this call, once, within five minutes. | The request itself confirms the operation. |
| A conflicting update | The form shows the conflict. | The error `stale` returns the current values and their version. | A `412` returns the current record and its `ETag`. |
| An update without its version | The form sends it. | `update-record` requires `version`. | A missing `If-Match` answers `428`. |

After a conflict, read the changes before deciding whether the update still makes sense. A write that goes through runs the resource's validation, transaction and hooks. Its [write event](../reference/events.md#write-events) carries its origin, so the activity log tells an AI client's change from a script's.

## Why it works this way

A rule about orders belongs to the order resource. When every client runs the resource's handlers, a team that adds a client adds no second copy of its validation, scope and policy, and a change to the policy reaches every client at once.

Each interface describes those handlers in its client's terms. An AI client discovers a few tools and asks for a resource's schema when it needs one. A script uses resource URLs, HTTP preconditions and the OpenAPI document. A person sees forms, confirmation dialogs and toasts.

Filament 6 serves a panel to the browser alone, and its documentation of AI covers coding agents through Laravel Boost. Halogen opens the resources themselves to the other two clients, so a script and an AI client inherit the rules that the panel's pages keep.

## See also

- How-to: [Serve an MCP server](../integrations/mcp-server.md)
- How-to: [Serve an HTTP API](../integrations/http-api.md)
- How-to: [Give clients scoped access](../integrations/access.md)
- Reference: [HTTP API requests and responses](../../shared/http-api.md)
- Explanation: [The life of a write](writes.md)
