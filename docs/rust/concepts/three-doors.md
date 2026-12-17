---
title: One panel, three interfaces
description: Compare how pages, the AI tools and the HTTP API authenticate, select records, confirm writes and handle conflicting updates.
type: explanation
related:
  - integrations/resource-access
  - integrations/assistant
  - integrations/http-api
  - concepts/writes
prerequisites:
  - concepts/authorization
---

A staff member can ship an order from a page, ask the panel's assistant to ship it, have an AI client ship it, or run a warehouse script. Each request reaches the same resource. If its policy ships an order only while it is open, every one of them follows that rule.

## Three interfaces, one resource

The pages serve people. The AI tools serve models, in two places: the assistant inside the panel and MCP clients outside it. The HTTP API serves scripts.

| | Pages | Assistant | MCP server | HTTP API |
|---|---|---|---|---|
| Caller | A user in the browser | A model, for the user beside it | An AI client, for its user | A script, for its user |
| Example path | `/admin/orders` | `/admin/assistant/conversations` | `POST /admin/mcp` | `/admin/api/orders` |
| Credential | The browser's session | The browser's session | A personal access token or an OAuth token | A personal access token or an OAuth token |
| Declaration | Registered pages | `fn ai` | `fn ai` | `fn api` |
| Open by default | The registered pages | Reads | Reads | Nothing |
| Answer | Pages, field errors and toasts | A conversation, with proposals | Structured tool results and errors | JSON, entity tags and problem details |

All of them are stable at 1.0. The MCP server uses [rmcp](https://github.com/modelcontextprotocol/rust-sdk), the official Rust SDK. The [local MCP server for coding agents](../getting-started/coding-agents.md) is another server, which reads the application's code over standard input and output and has no record operations.

A panel built with `Panel::without_ui` serves MCP, the API or both without browser pages, login or assets. In a [tenant panel](../tenancy/index.md), the tenant segment selects the records, as in `/admin/north-shop/mcp` and `/admin/north-shop/api`, and each request checks membership.

## Independent access declarations

Suppose AI should ship one order at a time while the warehouse script ships a selection. In `OrderResource`, `fn ai` returns `AiAccess::read().action::<MarkAsShipped>()`, and `fn api` returns `ApiAccess::read().bulk_action::<MarkSelectedAsShipped>()`.

The assistant and MCP clients then get the record action, and the script the bulk action. Each action must belong to the resource, which the panel checks at boot. `AiAccess::none()` closes a resource to every model while the script keeps working. [Choose what each resource opens to AI](../integrations/resource-access.md) covers `fn ai`.

## Effective permissions

Every request runs as one user, and three checks decide what it does:

1. The declaration for its interface opens the operation.
2. A token's grant holds the scope on this resource: `read`, `write`, `delete` or `actions`. The assistant has no token, and acts in the user's session.
3. The user's [policies and record scopes](authorization.md) allow the request.

A grant that lacks a required scope gives `403 insufficient_scope`. A record outside the user's scope looks missing. No grant widens the user's policy, and no model has an account of its own.

`without_fields` keeps a field from both AI interfaces, an admin's included. Keeping order notes private also rules out filtering or searching by them, since the orders that match would reveal what they say.

## Confirmation and stale writes

Consent to use a tool and the approval of one change are separate decisions. A token may allow deletes while the server still asks its user about each one.

| Situation | Pages | Assistant | MCP server | HTTP API |
|---|---|---|---|---|
| A write | The user submits it | The user approves the proposal, within an hour | It runs, but a destructive one | The request runs it |
| A destructive action | The user confirms in a modal | As any write | The client asks its user, within five minutes | The request itself confirms it |
| A conflicting update | The form shows the conflict | The approved call fails, and the model reads `stale` | `stale` returns the current values and the version | `412` returns the current representation and `ETag` |
| A missing version | The form supplies it | `update-record` requires `version` | `update-record` requires `version` | A missing required precondition returns `428` |

After a conflict, read the changes before deciding whether the update still makes sense. A write that runs follows the resource's validation, transaction and hooks. Its write event carries its origin, so the activity log tells a change via the assistant from one via an AI client or the API.

## Why it works this way

A rule belongs in the resource. Sharing the resource's handlers keeps validation and writes the same when a team adds another way in.

Each interface describes those handlers in its callers' terms. A model discovers a small set of tools and asks for a resource's schemas as it needs them. A script uses resource URLs, HTTP preconditions and the OpenAPI document. A person sees forms, confirmation dialogs and feedback. The assistant puts the person and the model on one page: the model proposes, and the person decides.

## See also

- How-to | [Choose what each resource opens to AI](../integrations/resource-access.md)
- How-to | [Add the in-panel assistant](../integrations/assistant.md)
- How-to | [Serve an HTTP API](../integrations/http-api.md)
- Explanation | [The life of a write](writes.md)
