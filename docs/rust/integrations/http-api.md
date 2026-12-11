---
title: Serve an HTTP API
description: Expose selected resource operations through a JSON API with scoped credentials, version preconditions, custom representations and OpenAPI documentation.
type: how-to
related:
  - shared/http-api
  - integrations/access
  - integrations/mcp-server
  - testing/http-api
prerequisites:
  - integrations
roadmap: [P59]
---

Expose selected resource operations to scripts while keeping the resource's access and write rules. Configure [bearer credentials](access.md) and read [interface boundaries](index.md) before registering endpoints.

## Enable the API

Register the panel API:

```rust,ignore {title="src/admin/mod.rs"}
use halogen::Panel;
use halogen::api::Api;
use halogen_react::React;

use crate::admin::resources::{OrderResource, ProductResource};
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .resource::<OrderResource>()
        .resource::<ProductResource>()
        .api(Api::new())
}
```

`Panel::api` registers its routes under `{panel}/api` among the panel's own routes, without sessions, CSRF or Inertia. Missing credentials receive an authentication challenge. The API is a separate door from the browser's routes and the [MCP server](mcp-server.md), into the same access boundary: each resource opens to scripts only what it declares, and its policies decide each request. The shared [HTTP API reference](../../shared/http-api.md) defines requests, responses and errors.

## Expose resource operations

Open each resource explicitly:

```rust,ignore {title="src/admin/resources/orders.rs"}
use halogen::api::ApiAccess;

use crate::admin::actions::MarkSelectedAsShipped;
use crate::models::Order;

fn api() -> ApiAccess<Self> {
    ApiAccess::read()
        .bulk_action::<MarkSelectedAsShipped>()
        .without_fields([Order::notes])
}
```

`ApiAccess::none` is the default. `read` opens lists and records; `create`, `update` and `delete` open individual writes. Typed action and relationship-manager registrations expose only those operations. MCP exposure is independent of API exposure.

`without_fields` narrows results for every user. User field authorization and query scopes still apply.

## Define a stable representation

Default lists and reads follow table and View projections. To decouple an integration from page layout, select a serializable representation with its schema:

```rust,ignore {title="src/admin/resources/products.rs"}
use halogen::api::ApiAccess;

use crate::api::ProductFeedItem;

fn api() -> ApiAccess<Self> {
    ApiAccess::read().representation::<ProductFeedItem>()
}
```

A custom `input::<I>` maps typed input into form state. Both shapes are validated. Representations and input cannot expand record scope or policy access.

## Run an exposed action

A resource action request includes selection and input. Use keys from the resource's documented route-key representation:

```shell
curl -X POST https://shop.example.com/admin/api/orders/actions/mark-selected-as-shipped \
  -H "Authorization: Bearer $SHOP_API_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"selection": {"keys": ["10263", "10264"]}, "input": {}}'
```

Queued work returns `202` and a progress location. Only its initiating user may read the run; others receive `404`. Resource-free actions and global search require separate registration on `Api`.

## Supply write preconditions

Send the record's ETag as `If-Match` for updates, deletes and versioned actions. Missing preconditions return `428`; stale preconditions return `412` without writing. Validation and authorization still run through resource handlers.

## Serve a panel without pages

Use an API-only panel when no browser UI is needed:

```rust,ignore {title="src/admin/mod.rs"}
use halogen::Panel;
use halogen::api::Api;

use crate::admin::resources::{OrderResource, ProductResource};
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .without_ui()
        .resource::<OrderResource>()
        .resource::<ProductResource>()
        .api(Api::new())
}
```

`without_ui` registers no login, root view, assets or Inertia middleware. It requires MCP or API and rejects page, widget and navigation registrations. Resources can supply representations and typed input without page builders.

## Apply tenant boundaries

Tenant endpoints use `{panel}/{tenant}/api`. Membership and tenant scope apply before record lookup. Another tenant's key returns `404`. Nested resources additionally require their authorized parent context.

## Limit requests and record their origin

`Api::rate_limit` bounds calls per credential and user. The activity log and authorization-denial events identify API origin. Choose resource grants that fit the integration rather than distributing an unrestricted admin credential.

## Export the API description

`GET {panel}/api/openapi.json` serves an OpenAPI 3.1 document of the exposed resources. The `halogen:openapi` command writes the same document from the booted application, for client generation and CI:

```shell
laravel halogen:openapi
```

The [protocol reference](../../shared/http-api.md#openapi) supplies the document's endpoint and error contract.

## Test an API request

Create a client under the integration user's scope:

```rust,ignore {title="tests/api.rs"}
app.halogen()
    .api(&staff)
    .scopes([Scope::Read])
    .get::<OrderResource>(&order.number)
    .await
    .assert_ok();
```

[Test the HTTP API](../testing/http-api.md) covers validation problems, preconditions, queued responses and denied records.

## See also

- How-to: [Serve an MCP server](mcp-server.md)
- How-to: [Scope records](../resources/scoping.md)
- Reference: [Console commands](../reference/commands.md)
- Explanation: [The life of a write](../concepts/writes.md)
