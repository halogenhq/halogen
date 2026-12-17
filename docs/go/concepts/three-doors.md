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

A staff member can ship an order from a page, ask an assistant to ship it or run a warehouse script. Each request reaches the same resource. If its policy allows shipping only while an order is open, all three clients have to follow that rule.

## Three clients, one resource

| | Pages | MCP server | HTTP API |
|---|---|---|---|
| Client | Panel user | Assistant acting for a user | Script acting for a user |
| Example path | `/admin/orders` | `POST /admin/mcp` | `/admin/api/orders` |
| Credential | Browser session | Personal access token or OAuth access token | Personal access token or OAuth access token |
| Default resource access once enabled | Registered pages | Reads | None |
| Response | Pages, field errors and toasts | Structured tool results and errors | JSON, entity tags and problem details |

All three interfaces are stable at 1.0. The MCP server uses the official [Go SDK](https://github.com/modelcontextprotocol/go-sdk). The [local MCP server for coding agents](../getting-started/coding-agents.md) inspects the application over standard input and output. It has no record operations.

A panel with `WithoutUI` can serve MCP, the API or both without browser pages, login or assets. In a [tenant panel](../tenancy/index.md), the tenant segment selects the records, for example `/admin/north-shop/mcp` and `/admin/north-shop/api`. Each request checks membership.

## Independent access declarations

Suppose the assistant should ship one order at a time while the warehouse script ships a selection. The orders' `AI` function can return `ai.NewReadAccess().Action[MarkAsShipped]()`. Their `API` function can return `api.NewReadAccess().BulkAction[MarkSelectedAsShipped]()`.

That gives the assistant the record action and the script the bulk action. Each action must already belong to the resource, which the panel checks at boot. A separate declaration lets you close a resource to assistants with `ai.NewAccess()` while the script keeps working.

## Effective permissions

For a client with a bearer credential, the panel checks three things.

1. The declaration for this interface opens the operation.
2. The credential grants the relevant scope on this resource.
3. The user's [policies and record scopes](authorization.md) allow the request.

A grant that lacks a required scope can produce `403 insufficient_scope`. A record outside the user's scope looks missing. Giving the client a wider grant can't change the user's policy.

A declaration can keep columns back with `WithoutFields`. For example, keeping the orders' notes private also rules out filtering or searching by those notes. Otherwise the set of matching orders could reveal their contents.

## Confirmation and stale writes

Consent to use a tool and confirmation of a specific change are separate decisions. A token may allow deletes while the server still requires the user's approval for each delete.

| Situation | Pages | MCP server | HTTP API |
|---|---|---|---|
| Destructive action | The user confirms in a modal. | The client requests confirmation for this call, valid for five minutes. | The request itself confirms the operation. |
| Conflicting update | The form shows the conflict. | `stale` returns current values and the version. | `412` returns the current representation and `ETag`. |
| Missing update version | The form supplies it. | `update-record` requires `version`. | A missing required precondition returns `428`. |

After a conflict, read the changes before deciding whether the update still makes sense. Successful writes follow the resource's validation, transaction and hooks. [Write events](../reference/events.md#write-events) carry the origin, so the activity log can distinguish an assistant's change from a script's.

## Why it works this way

A policy change belongs in the resource. Sharing the resource's handlers keeps validation and writes consistent when a team adds another client.

The interfaces describe those handlers in terms their clients use. An assistant discovers a small set of tools and asks for resource schemas as needed. A script uses resource URLs, HTTP preconditions and the OpenAPI document. A person sees forms, confirmation dialogs and feedback in the panel.

## See also

- How-to: [Serve an MCP server](../integrations/mcp-server.md)
- How-to: [Serve an HTTP API](../integrations/http-api.md)
- How-to: [Give clients scoped access](../integrations/access.md)
- Explanation: [The life of a write](writes.md)
