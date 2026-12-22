---
title: Introduction
description: Choose how people, AI clients and scripts work with the same records, and decide which operations each can use.
type: explanation
related:
  - integrations/resource-access
  - integrations/mcp-server
  - integrations/http-api
  - integrations/assistant
prerequisites:
  - users-and-access/authorization
---

Shop's staff can ship an open order from its page. To let a warehouse script ship orders, expose the action through the [HTTP API](http-api.md). To let staff ask for the same change in words, offer the action to AI.

## One panel, three interfaces [#three-doors]

The panel serves pages to people, tools to models and JSON to scripts. Choose where the request starts.

| Caller | Entry point | Identity | Result |
|---|---|---|---|
| Panel user | `/admin/orders` | Browser session | Page, field errors or toast |
| [Assistant](assistant.md) beside the page | `/admin/assistant/conversations` | Same session | Streamed answer, proposed change or [screen](screens.md) |
| External AI client | [MCP server](mcp-server.md) at `/admin/mcp` | Bearer token | Tool result |
| Warehouse script | [HTTP API](http-api.md) at `/admin/api/orders` | Bearer token | JSON and HTTP status |

The assistant and MCP clients share the resource's [AI access](resource-access.md) declaration. Resources allow reads by default. Review every resource before enabling either service. The HTTP API starts with every operation closed.

For example, expose the record action `MarkAsShipped` to AI and the bulk action `MarkSelectedAsShipped` to the API. Staff can ask the assistant about one order while a script processes a shipment. Neither declaration changes the buttons on the order page.

## Who can ship an order

Start with the [policy](../users-and-access/authorization.md). Shop checks that the order is open when someone tries to ship it. Each interface runs the action as the user, with the same record scope and authorization. A request outside the user's record scope sees a missing order.

For a client, the resource must also expose the action and the credential must grant `actions` on `orders`. Issue a [personal access token](access.md) for a script or let a client ask its user for [OAuth consent](oauth.md). In a [panel with tenants](../users-and-access/tenancy.md), use the tenant's URL and check membership as well as the grant.

The assistant needs no client token. It asks the user to approve every write. MCP requires confirmation for destructive operations. An HTTP request can commit a change directly, so put any review your script needs before the request.

## Why share the resource

Shipping changes the order's status and records when it shipped. Keeping that work in the action gives a script and a panel user the same result. A change to the policy reaches both. Form writes also reuse the resource's validation and [write hooks](../getting-started/how-it-works.md#writes).

Each interface can still handle a stale edit in its own terms. A person sees a conflict on the form. A tool returns `stale`. A script gets `412` and the current entity tag. Read the changed values before retrying. The [activity log](../resources/activity-log.md) identifies the actor and the origin of a write.

[Filament's AI guide](https://github.com/filamentphp/filament/blob/6.x/docs/01-introduction/03-ai.md) covers coding agents that help build a panel. Halogen's [development server](../getting-started/coding-agents.md) serves that purpose. Connect to the panel's MCP endpoint to work with records.
