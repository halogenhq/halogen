---
title: One panel, three interfaces
description: How the panel's pages, its MCP server and its HTTP API reach the same resources through one set of policies, validation, writes and events.
type: explanation
related:
  - integrations/mcp-server
  - integrations/http-api
  - integrations/access
  - concepts/writes
prerequisites:
  - concepts/authorization
roadmap: [P55, P59]
---

A panel serves its users in three ways: its pages in the browser, its MCP server to AI clients such as Claude, and its HTTP API to scripts. Each is a door into the same resources. A call through any of them runs the resource's own policies, scope, projection, validation, transaction, hooks and write events, so a rule you write once holds for a member of the team at the keyboard, for the model acting as them and for the script running on their token.

## Three clients, one resource

| | Pages | MCP server | HTTP API |
|---|---|---|---|
| Client | A person in the browser | An AI client | A script |
| Path | `/admin/..` | `POST /admin/mcp` | `/admin/api/..` |
| Credential | The session | A personal access token or an OAuth token of the server's | A personal access token |
| Opens by default | The pages you register | Reads | Nothing |
| Answers | Pages, field errors, toasts | Tool results and tool errors | JSON, `ETag`s and problem details |
| Status at 1.0 | Stable | Experimental | Stable |

In a panel with [tenants](../tenancy/index.md) each door sits under the tenant's segment, `/admin/{tenant}/mcp` and `/admin/{tenant}/api`, behind the same membership check as the pages. A panel built `without_ui` keeps the MCP server, the API or both and drops the pages, the login and the assets.

The MCP server is experimental at 1.0: it runs on the rmcp crate until Laravel for Rust's own MCP server lands, and its Rust API changes to follow the framework's when it moves, outside 1.0's compatibility promise. The HTTP API stands on Halogen's own tokens and handlers, and is stable.

## Each door opens on its own

A resource says what each door reaches, with a declaration per door:

```rust,ignore {title="src/admin/resources/orders.rs"}
use halogen::api::ApiAccess;
use halogen::mcp::McpAccess;

use crate::admin::actions::{MarkAsShipped, MarkSelectedAsShipped};
use crate::models::{Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    /// The team asks Claude about the orders and has it ship one.
    fn mcp() -> McpAccess<Self> {
        McpAccess::read()
            .action::<MarkAsShipped>()
            .description("The customers' orders, which the team ships.")
    }

    /// The warehouse's script ships the orders it packed.
    fn api() -> ApiAccess<Self> {
        ApiAccess::read().bulk_action::<MarkSelectedAsShipped>()
    }

    // form, table and actions as in the rest of Shop
}
```

Opening an operation to one door opens nothing to the other. The MCP server reads a resource unless its `fn mcp` returns `McpAccess::none()`, since an AI client acts within what its user allowed on the consent screen. The API opens nothing until `fn api` says so, since no one consents to a script's call. An action or a relation manager that a declaration names must be one the resource has, or the panel fails its boot check.

## A credential narrows, never widens

An operation runs when three things allow it: the resource's declaration for the door, the credential's scopes (`read`, `write`, `delete`, `actions`, over every resource or some), and the user's policy on the record. A token never grants what the user's policy denies. A token's scope that the call lacks is a refusal the client can act on: the MCP server asks its client to step up, and the API answers `403` with `error="insufficient_scope"`.

Tenant and record scopes apply before any record is read, so a record outside them is "not found" at every door. A field that a declaration keeps out with `without_fields` leaves every answer and is never searched, filtered, sorted or summed for that door, since a match would tell its value. Each write's events carry the door as their origin, so the activity log reads "via Claude" or "via the API".

## Confirmation and stale writes

Each door asks for the user's confirmation and refuses a stale write in its own words:

| | Pages | MCP server | HTTP API |
|---|---|---|---|
| A destructive operation | The action's confirmation modal | The user confirms through the client, bound to the call's arguments for five minutes | The call is the confirmation |
| A record changed since it was read | The form's conflict, with both versions | A tool error with the current values and version | `412` with the record as it is now and its `ETag` |
| No version sent | The form always sends one | `update-record` requires one | `428` |

The obligation is the same: no door writes over a change its client hasn't read.

## Why it works this way

A second implementation of a resource's writes for machines would drift from the pages' rules, and each security fix would land in one place and miss the other. Building each door on the panel's own handlers keeps one boundary to audit and fix.

The doors differ where their clients do. A model reads a fixed set of tools that describe each resource on demand, rather than a tool per resource and operation, which grows past what a model chooses well among. A script reads resource routes, an OpenAPI document and HTTP's own preconditions and problem details, which any HTTP client and code generator understands. Filament leaves machine interfaces to plugins and the application's routes; Halogen declares them beside the resource, so a field kept out or a scope narrowed holds wherever the resource is reached.

## See also

- How-to: [Serve an MCP server](../integrations/mcp-server.md)
- How-to: [Serve an HTTP API](../integrations/http-api.md)
- How-to: [Give clients access](../integrations/access.md)
- Explanation: [The life of a write](writes.md)
