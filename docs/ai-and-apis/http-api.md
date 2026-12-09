---
title: Serve an HTTP API
description: Expose chosen resources and actions as a JSON API beside the panel's pages, or serve a panel with no pages at all.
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

Let the warehouse's label printer list the orders to ship and mark them shipped in one call, and let a price comparison site read the catalog, over a JSON API that runs the panel's own rules.

Before you start: read [AI and APIs](index.md). A script signs in with a [personal access token](access.md) or an OAuth token, as its user.

## Turn the API on

`Panel::api(Api::new())` serves the panel's API under `{panel}/api`:

```rust,ignore {title="src/admin/mod.rs"}
use halogen::Panel;
use halogen::api::Api;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .resource::<OrderResource>()
        .resource::<ProductResource>()
        .api(Api::new())
}
```

The routes run under the panel's own middleware, without its session, CSRF check or Inertia, and authenticate a bearer credential. A request without one gets `401` with a `WWW-Authenticate` challenge, never a redirect to the login page. The credential's scopes narrow what its user may do, as for an [MCP client](mcp-server.md).

## Expose a resource

Nothing reaches the API until a resource opens it: a resource's `api` returns its `ApiAccess`, which is `ApiAccess::none()` unless it says otherwise. MCP reads by default because each client asks its user's consent; an API route has no such step, so it opens nothing on its own, reads included.

```rust,ignore {title="src/admin/resources/orders.rs"}
use halogen::api::ApiAccess;

use crate::admin::actions::MarkSelectedAsShipped;

#[halogen::resource(model = Order, policy = OrderPolicy, record_title_attribute = Order::number)]
impl OrderResource {
    fn api() -> ApiAccess<Self> {
        ApiAccess::read()
            .bulk_action::<MarkSelectedAsShipped>()
            // The customer's notes hold door codes and phone numbers.
            .without_fields([Order::notes])
    }

    // form, table and actions as before
}
```

| Method | Opens |
|---|---|
| `ApiAccess::none()` | Nothing: the default |
| `ApiAccess::read()` | `GET` of the list and of one record |
| `create()`, `update()`, `delete()` | `POST`, `PATCH` and `DELETE` |
| `action::<A>()`, `bulk_action::<A>()` | `POST …/actions/{action}` for that action |
| `relation_manager::<M>()` | A relation manager's attach, detach, associate and dissociate |
| `without_fields([..])` | Keeps the fields out of every response, for every user |
| `representation::<R>()` | Replaces a record's representation with your type |
| `input::<I>()` | Replaces the form's input for writes with your type |

A resource with `read()` alone refuses `POST`, a resource that doesn't call `api` has no route at all, and exposure through MCP never implies the API, or the reverse. Shop's customers keep `none()`, so no script reads them.

## Shape what a record looks like

A record's representation is the View page's projection for one record and the table's for a list, narrowed by `visible_to` and `without_fields`. `representation::<R>()` replaces it with a type of yours, built from the record, so the API keeps a stable shape while the panel's table changes:

```rust,ignore {title="src/api/product_feed_item.rs"}
use schemars::JsonSchema;
use serde::Serialize;

/// A product as the price comparison site reads it.
#[derive(Serialize, JsonSchema)]
pub struct ProductFeedItem {
    pub sku: String,
    pub name: String,
    pub price: String,
    pub in_stock: bool,
}

impl From<Product> for ProductFeedItem {
    fn from(product: Product) -> Self {
        Self {
            sku: product.sku,
            name: product.name,
            price: product.price.to_string(),
            in_stock: product.stock > 0,
        }
    }
}
```

```rust,ignore {title="src/admin/resources/products.rs"}
fn api() -> ApiAccess<Self> {
    ApiAccess::read().representation::<ProductFeedItem>()
}
```

`input::<I>()` does the same for writes: `I` derives `halogen::Input` and converts into the form's state, so a client sends a simpler shape than the form, validated as both. The resource's policy and query scope still apply.

## Run actions

`POST {panel}/api/{resource}/actions/{action}` runs an exposed action on a selection, `{ "keys": [..] }` or `{ "all": true, "filters": {..}, "search": "..", "except": [..] }`, with its input. The response holds each record's outcome and the action's data. The warehouse's script ships every processing order but two in one call:

```shell
curl -X POST https://shop.example.com/admin/api/orders/actions/mark-selected-as-shipped \
  -H "Authorization: Bearer $SHOP_API_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"selection": {"all": true, "filters": {"status": "processing"}, "except": ["10263", "10270"]}}'
```

A [queued action](../actions/queued-actions.md) answers `202 Accepted` with a `Location` at `{panel}/api/runs/{id}`, which the user who started it reads for the batch's status and outcome; anyone else gets `404`.

`Api::action::<A>()` exposes an action that belongs to no resource at `POST {panel}/api/actions/{action}`, under its own authorization, and `Api::search()` serves the global search at `GET {panel}/api/search?search=`.

## Write safely

Writes need the record's current version. A record's `ETag` is its version token: `PATCH`, `DELETE`, and an action that requires a version need `If-Match` with it. Without it the answer is `428 Precondition Required`, and with a stale one `412 Precondition Failed` with the current representation, so a script reads again rather than overwriting someone's change in the panel. Every error is `application/problem+json`; [HTTP API reference](http-api-reference.md) lists them.

## Serve a panel with no pages

`Panel::without_ui()` boots a panel with no pages, login, assets or Inertia: only its API, its MCP server, or both. A partner integration at `/partners` might serve the catalog and nothing else:

```rust,ignore {title="src/partners/mod.rs"}
use halogen::Panel;
use halogen::api::Api;

pub fn panel() -> Panel<User, Partners> {
    Panel::new(PartnerPolicy::use_api)
        .id::<Partners>()
        .path("/partners")
        .without_ui()
        .resource::<ProductResource>()
        .api(Api::new())
}
```

A resource in such a panel declares its representation and input with `ApiAccess` and needs no form or table. The panel fails to boot when it serves neither an API nor an MCP server, and when a page, a widget or a navigation item is registered on it.

## Serve under tenants

In a panel with [tenants](../panels/tenancy.md), the API is served under the tenant, `{panel}/{tenant}/api/..`, with the panel's membership check. A credential limited to some tenants is refused under another, and another store's order is a `404`.

## Limit the rate

`Api::rate_limit` limits requests per credential and per user, with a smaller limit for writes, as the MCP server does. A denied request dispatches the `AuthorizationDenied` security event with the origin `Api`, and a write is logged as its user's: the order's timeline reads **Sam Rivera via the API**.

## Describe the API

`GET {panel}/api/openapi.json` serves an OpenAPI 3.1 document of what the panel exposes, built at boot from the same JSON Schemas as the MCP tools, so the API and MCP describe one shape. `laravel halogen:openapi` writes it to a file for CI and client generators.

## Test it

`app.halogen().api(&user).scopes([..])` returns a client over the panel's API, with `assert_problem(422, "/shipping_country")`, `assert_precondition_failed()` and `assert_accepted()` beside the usual response assertions:

```rust,ignore {title="tests/api.rs"}
app.halogen()
    .api(&staff)
    .scopes([Scope::Read])
    .get::<OrderResource>(&order.number)
    .await
    .assert_ok();
```

See [Test the MCP server, the API and the assistant](../testing/ai-and-api.md).

## See also

- Reference: [HTTP API reference](http-api-reference.md)
- Guide: [Give AI clients access](access.md)
- Concept: [One panel, three doors](../core-concepts/three-doors.md)
- Testing: [Test the MCP server, the API and the assistant](../testing/ai-and-api.md)
