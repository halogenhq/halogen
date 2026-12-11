---
title: Serve an HTTP API
description: Expose selected resource operations through a JSON API with scoped credentials, version preconditions, custom representations and OpenAPI documentation.
type: how-to
related:
  - ai-and-apis/http-api-reference
  - ai-and-apis/access
  - ai-and-apis/mcp-server
  - testing/ai-and-api
prerequisites:
  - ai-and-apis
roadmap: [P59]
---

Expose Shop's orders and catalog to scripts through a JSON API that applies the resources' policies and write rules.

Before you start: [AI and APIs](index.md) explains exposure, grants and policies. Clients authenticate as a user through personal or OAuth access tokens.

## Enable the API

Register resources and call `Panel::api(Api::new())`:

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

The API lives under `{panel}/api`. Its routes use the panel's middleware without sessions, CSRF or Inertia. Requests require a bearer credential; missing credentials receive `401` with `WWW-Authenticate`, rather than a login redirect.

## Expose resource operations

Add `api` to Shop's `OrderResource` implementation beside its form, table and action registrations:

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

This opens order reads and the bulk shipping action, excluding delivery notes. A resource defaults to `ApiAccess::none()`, so registering it on the panel alone exposes no API route.

| Method | Effect |
|---|---|
| `ApiAccess::none()` | Exposes nothing; the default |
| `ApiAccess::read()` | Opens list and record reads |
| `create()`, `update()`, `delete()` | Opens `POST`, `PATCH` and `DELETE` writes |
| `action::<A>()`, `bulk_action::<A>()` | Opens the named action |
| `relation_manager::<M>()` | Opens the manager's attach, detach, associate and dissociate operations |
| `without_fields([..])` | Excludes typed fields from responses for every user |
| `representation::<R>()` | Selects a record representation |
| `input::<I>()` | Selects write input that maps into form state |

Read exposure alone refuses `POST`. MCP exposure and API exposure are independent. Leave `CustomerResource` closed to keep customer records out of integrations.

## Define a stable representation

By default, record reads use the View page's projection and lists use the table's. `visible_for` and `without_fields` narrow both. To give consumers a shape independent of table changes, supply a representation implementing `Serialize + JsonSchema`, built from the record.

For example, define `ProductFeedItem` with the SKU, name, price and stock availability, then select it in `ProductResource::api`:

```rust,ignore {title="src/admin/resources/products.rs"}
use halogen::api::ApiAccess;

use crate::api::ProductFeedItem;

fn api() -> ApiAccess<Self> {
    ApiAccess::read().representation::<ProductFeedItem>()
}
```

For writes, `input::<I>()` accepts a type deriving `halogen::Input` that converts into the form's state. Both input shapes are validated. Custom representations and input retain the resource's query scope and policies.

## Run an exposed action

The resource action endpoint takes `selection` and `input`. A selection contains explicit keys, or all matches with filters, search and exclusions. For example, the warehouse can ship two selected orders:

```shell
curl -X POST https://shop.example.com/admin/api/orders/actions/mark-selected-as-shipped \
  -H "Authorization: Bearer $SHOP_API_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"selection": {"keys": [42, 43]}, "input": {}}'
```

The response contains per-record outcomes and the action's data. A [queued action](../actions/queued-actions.md) returns `202 Accepted` and a `Location` at `{panel}/api/runs/{id}`. Its starter can read progress and the outcome; other users receive `404`.

Use `Api::action::<A>()` for an action without a resource, served at `{panel}/api/actions/{action}` under its own authorization. `Api::search()` enables global search at `{panel}/api/search?search=`.

## Supply write preconditions

A record's `ETag` carries its version. Send it as `If-Match` for `PATCH`, `DELETE` and actions requiring a version. Missing preconditions receive `428 Precondition Required`. Stale versions receive `412 Precondition Failed` with the current representation and leave the record untouched.

Writes use the resource's store, update and destroy paths, including authorization, validation, transactions, hooks, events and the activity log. [HTTP API reference](http-api-reference.md) lists query parameters, responses and `application/problem+json` errors.

## Serve a panel without pages

Call `Panel::without_ui()` to serve the API, MCP, or both without panel pages:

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

Such a panel registers no login, assets, root view or Inertia middleware. Its resources can declare representations and inputs without forms or tables. Boot fails if it serves neither API nor MCP, or if you register a page, widget or navigation item.

## Apply tenant boundaries

In a panel with [tenants](../panels/tenancy.md), endpoints live under `{panel}/{tenant}/api`. Membership and tenant query conditions apply. A credential restricted to selected tenants is refused elsewhere; another tenant's record returns `404`.

## Limit requests and record their origin

`Api::rate_limit` limits requests per credential and user, with a smaller allowance for writes. Policy denials dispatch `AuthorizationDenied` with origin `Api`. Writes identify the user and interface in the activity log, such as **Sam Rivera via the API**.

The same scope check used by an [MCP client](mcp-server.md) constrains the credential. See [Give AI clients access](access.md) for personal-token grants.

## Export the API description

`GET {panel}/api/openapi.json` serves the OpenAPI 3.1 document built at boot from the exposed resources. Its JSON Schemas share the MCP tools' source. `laravel halogen:openapi` writes the document for CI or client generation.

## Test an API request

Create an API test client with the user and scopes the integration uses:

```rust,ignore {title="tests/api.rs"}
app.halogen()
    .api(&staff)
    .scopes([Scope::Read])
    .get::<OrderResource>(&order.number)
    .await
    .assert_ok();
```

Assertions include `assert_problem(422, "/shipping_country")`, `assert_precondition_failed()` and `assert_accepted()`, alongside ordinary response assertions.

## See also

- Reference: [HTTP API reference](http-api-reference.md)
- Guide: [Give AI clients access](access.md)
- Concept: [One panel, three doors](../core-concepts/three-doors.md)
- Testing: [Test the MCP server, the API and the assistant](../testing/ai-and-api.md)
