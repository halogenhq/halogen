---
title: One panel, three interfaces
description: Compare browser pages, MCP and the HTTP API as interfaces to the same authorized resource operations.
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

Browser pages, MCP and the HTTP API reach the same resource rules through different transports. A panel can serve people, AI clients and scripts without maintaining separate versions of its policies, validation and writes.

## Clients and exposure

| Interface | Authentication | Resource exposure | Feedback |
|---|---|---|---|
| Browser pages | Session | Registered pages and operations | Field errors, redirects and toasts |
| MCP | Personal token or OAuth access token | Policy-authorized reads by default | Tool results, input errors and confirmation |
| HTTP API | Personal token or OAuth access token | Explicit opt-in, including reads | Representations and problem details |

The conventional paths are `/admin/...`, `/admin/mcp` and `/admin/api/...`. Tenant panels place their tenant segment before the interface. An API-only or agent-only panel can use `without_ui` to omit page, login and asset routes.

## Declarations at each boundary

Enable the interface on the panel and register its resources:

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


Exposure is independent for each interface. Orders can expose MCP reads and the shipping action while offering API reads alone:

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


The MCP action must also be declared by the resource. Exposure doesn't create an action implementation. To keep customers out of MCP, declare:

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


The API remains closed without an `api` declaration. Enabling MCP doesn't implicitly open API routes.

## Rights, credentials and data

An operation must fit the user's policy rights, the credential's scopes and the resource's exposure. A credential narrows access; it cannot grant something the user is denied. Tenant and resource scopes constrain record lookup before record-level authorization.

List representations use declared table values, and single-record representations follow View projection. Field authorization still applies. Per-interface withheld fields also stay out of MCP search, sorting, filtering and aggregation, where a match could otherwise reveal them.

The browser uses its session and request-forgery protection. Machine requests authenticate their bearer credential rather than borrowing a browser session. OAuth tokens have a resource audience; a token issued for another resource isn't accepted as a panel token.

All writes reuse the resource's lifecycle. Events identify the origin, so an activity timeline can distinguish an AI client's change from a page save.

## Confirmation and concurrent changes

A browser action can open a confirmation modal. MCP destructive operations use confirmation bound to the user, operation and arguments. Form elicitation lets the client collect approval; URL elicitation can take the user to the panel. A client unable to obtain required confirmation is refused.

The HTTP API treats its write request as confirmation and uses HTTP preconditions. An update needing a version requires `If-Match`; a missing precondition returns `428`, and a stale value returns `412`.

MCP uses the version returned by record retrieval and reports stale permitted values as a tool error. Pages use the loaded form version and conflict feedback. Different response formats preserve the same obligation to avoid a stale write.

## Why it works this way

One persistence boundary keeps security and validation fixes shared. Separate exposure settings let you open a script workflow without making every page operation remotely available.

A fixed MCP tool set describes resources on demand rather than growing a tool per resource. HTTP clients use resource routes, OpenAPI and preconditions. These are transport choices around the application's record operations.

Filament applications can build machine interfaces through routes and plugins. Halogen declares them alongside resource capabilities so scopes and field projection remain part of the same design. See the integration guides for credentials, response details and client setup.

## See also

- How-to: [Serve an MCP server](../integrations/mcp-server.md)
- How-to: [Serve an HTTP API](../integrations/http-api.md)
- How-to: [Give clients access](../integrations/access.md)
- Testing: [Test machine interfaces](../testing/mcp.md)
