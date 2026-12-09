---
title: One panel, three doors
description: How browser pages, MCP and the HTTP API share resource rules while controlling exposure, credentials, confirmation and response formats independently.
type: concept
related:
  - ai-and-apis/mcp-server
  - ai-and-apis/http-api
  - ai-and-apis/access
  - core-concepts/writes
  - testing/ai-and-api
prerequisites:
  - core-concepts/authorization
roadmap: [P55, P59]
---

A panel's browser pages, MCP server and HTTP API give different clients access to its resources. They share the resource's access rules and write lifecycle, while each interface controls its exposure, authentication and responses. This lets a script or an AI client act within a user's rights without maintaining another set of resource rules.

## Interfaces and defaults

| | Browser pages | MCP server | HTTP API |
|---|---|---|---|
| Client | A person using the panel | An AI client acting for a user | A script or service acting for a user |
| Path | `/admin/...` | `/admin/mcp` | `/admin/api/...` |
| Authentication | Session | Personal token or OAuth access token | Personal token or OAuth access token |
| Panel declaration | UI enabled by default | `Panel::mcp(Mcp::new())` | `Panel::api(Api::new())` |
| Resource exposure | Declared pages and operations | Policy-authorized reads by default | Nothing by default |
| Error presentation | Field errors and toasts | Tool errors naming failed inputs | `application/problem+json` |

The machine interfaces authenticate bearer credentials without relying on the browser's session or CSRF token. A panel can use `Panel::without_ui()` to serve MCP, the API or both without page, login or asset routes.

## Panel and resource declarations

The panel enables the interfaces and registers its resources:

```rust,ignore {title="src/admin/mod.rs"}
use halogen::Panel;
use halogen::api::Api;
use halogen::mcp::Mcp;
use halogen_react::React;

use crate::admin::resources::{CustomerResource, OrderResource};
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .mcp(Mcp::new())
        .api(Api::new())
        .resource::<OrderResource>()
        .resource::<CustomerResource>()
}
```

Each resource then declares its exposure. These order declarations permit MCP reads and `MarkAsShipped`, and API reads:

```rust,ignore {title="src/admin/resources/orders.rs"}
use halogen::api::ApiAccess;
use halogen::mcp::McpAccess;

use crate::admin::actions::MarkAsShipped;
use crate::models::{Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn mcp() -> McpAccess<Self> {
        McpAccess::read()
            .action::<MarkAsShipped>()
            .description("The customers' orders, which the team ships.")
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read()
    }

    // form, table and record_actions as in the rest of Shop
}
```

The customer resource can withhold its records from MCP:

```rust,ignore {title="src/admin/resources/customers.rs"}
use halogen::mcp::McpAccess;

use crate::models::{Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl CustomerResource {
    fn mcp() -> McpAccess<Self> {
        McpAccess::none()
    }

    // form and table as in the rest of Shop
}
```

`mcp` and `api` belong beside `form` and `table` in the resource impl. Customers need no API declaration to remain absent there, because the API default is `ApiAccess::none()`.

## Shared access and data boundaries

A request's permitted operations are the intersection of the user's rights, the credential's scopes and the resource's exposure through that interface. Credentials can narrow access by operation, resource and tenant. They cannot grant an operation the user's policy denies.

Tenant and resource scopes apply before record authorization. Tenant panels mount their machine endpoints beneath `/admin/{tenant}/mcp` and `/admin/{tenant}/api/...`; a record outside the identified tenant or resource scope is not found.

Default list representations use table projection; single-record representations use View-page projection. Field authorization narrows both. `without_fields` can withhold a column from one interface even when the user can see it on a page. MCP also excludes withheld fields from search, filters, sorting and aggregation so those operations cannot disclose their values.

Creates, updates and deletes reuse [the resource write lifecycle](writes.md). Actions keep their typed input and authorization. Write events record the origin, allowing the activity timeline to identify a change made through an AI client or the API. Requests are limited per credential and user, with a smaller write limit, and denials produce security events.

## Confirmation and concurrent writes

Browser actions use the panel's confirmation modal. MCP requires user confirmation for deletion and actions marked destructive or requiring confirmation. The server returns a form elicitation with state signed and bound to the user, tool and arguments. Acceptance retries the same operation; decline or cancellation ends it. Without form elicitation, URL elicitation sends the user to the panel's modal. A client supporting neither is refused.

The API treats its request as the operation's confirmation and uses HTTP preconditions to guard concurrent writes:

| Interface | Concurrency value | Stale result |
|---|---|---|
| Pages | The form's loaded version | Redirect with conflict data for merging |
| MCP | The version from `get-record` | Tool error with current permitted values |
| API | `If-Match` carrying the record's `ETag` | `412 Precondition Failed` with the current representation |

API updates, deletes and actions requiring a version return `428 Precondition Required` when `If-Match` is absent. A stale operation writes nothing.

## Descriptions for clients

MCP provides eight resource tools: `describe-resources`, `list-records`, `get-record`, `search-records`, `create-record`, `update-record`, `delete-record` and `run-action`. Resource descriptions supply fields, filters, operations and input schemas on demand. The [composed-screen tool](../ai-and-apis/assistant.md#open-a-composed-screen) uses a closed catalog resolved under access checks.

Record content is returned as untrusted application data. Tool descriptions come from application declarations, and resource tools do not execute SQL, code or URLs supplied by record content.

The API describes its exposed operations with OpenAPI 3.1, using the same generated input schemas. Its problem responses identify failed inputs with JSON Pointers. The transport differs; the application rules behind it stay in the resource.

## Why it works this way

Reusing resource operations keeps policy, projection and validation fixes in one place. Separate implementations for scripts and AI clients would each need to reproduce those checks.

Exposure remains independent. MCP's default reads operate under client consent and credential scopes; the API requires explicit resource exposure, including reads. Enabling one interface grants nothing to the other.

Generic MCP tools keep the tool set fixed as resources grow. HTTP clients instead use resource routes, standard preconditions and problem details. Filament applications commonly provide these integrations through application routes or plugins; Halogen defines them at the panel's resource boundary.

## See also

- How-to: [Serve an MCP server](../ai-and-apis/mcp-server.md)
- How-to: [Serve an HTTP API](../ai-and-apis/http-api.md)
- How-to: [Give AI clients access](../ai-and-apis/access.md)
- Testing: [Test the MCP server, the API and the assistant](../testing/ai-and-api.md)
