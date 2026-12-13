---
title: Serve an HTTP API
description: Open chosen resource operations to scripts as JSON over HTTP, with personal access tokens, ETag preconditions, problem details and an OpenAPI document.
type: how-to
related:
  - shared/http-api
  - integrations/access
  - testing/http-api
  - integrations/mcp-server
prerequisites:
  - integrations
  - concepts/three-doors
roadmap: [P59]
---

A shipping script calls `GET /admin/api/orders?read=pending`, marks the orders it packed as shipped with one `POST`, and corrects an order's notes with a `PATCH` that carries the order's `ETag`. It acts as the member of the team whose [personal access token](access.md) it sends, under that member's policies, and reaches only what each resource opens to the API. The [HTTP API reference](../../shared/http-api.md) defines every request and response; this page declares them.

## Enable the API

Turn the API on in the panel, beside the personal access tokens that scripts authenticate with:

```rust,ignore {title="src/admin/mod.rs"}
use halogen::Panel;
use halogen::api::Api;
use halogen_react::React;

use crate::admin::resources::{CustomerResource, OrderResource};
use crate::models::{AccessToken, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .access_tokens::<AccessToken>()
        .api(Api::new())
        .resource::<OrderResource>()
        .resource::<CustomerResource>()
}
```

`Panel::api` serves `{panel}/api`, or `{panel}/{tenant}/api` in a panel with tenants. Its routes run their own middleware: a throttle of 600 calls a minute per address, a 4 MB body limit and the resource server, without the panel's session, CSRF check or Inertia. Each resource answers under its own path, `/admin/api/orders` and `/admin/api/orders/{key}`, with `/actions/{action}` and `/{key}/relationships/{relation}` below it. Every other path under `/api` is a `404` problem, never the login page.

The API takes personal access tokens alone. The panel's OAuth server issues its tokens for the [MCP server](mcp-server.md), bound to that server's URL (RFC 8707), so none of them works here. A panel that keeps no personal access tokens fails the boot check:

```text
its API takes personal access tokens, which the panel keeps none of: add `.access_tokens::<S>()`, with the model that `halogen:install --ai` writes
```

A request without a working token is a `401` with `WWW-Authenticate: Bearer resource_metadata=".../.well-known/oauth-protected-resource/admin/api", scope="read"`, and the metadata at that URL names the API and its scopes.

## Open a resource's operations

A resource opens nothing to the API until its `fn api` says so, since an API call asks no one for consent:

```rust,ignore {title="src/admin/resources/orders.rs"}
use halogen::api::ApiAccess;

use crate::admin::actions::{MarkAsShipped, MarkSelectedAsShipped};
use crate::admin::relation_managers::ItemsRelationManager;
use crate::models::Order;

impl OrderResource {
    /// The warehouse's script reads the orders, corrects their notes and ships them.
    fn api() -> ApiAccess<Self> {
        ApiAccess::read()
            .update()
            .action::<MarkAsShipped>()
            .bulk_action::<MarkSelectedAsShipped>()
            .relation_manager::<ItemsRelationManager>()
            .without_fields([Order::user_id])
            .description("The customers' orders, which the warehouse ships.")
    }
}
```

| Setter | Opens |
|---|---|
| `ApiAccess::none()` | Nothing, as without `fn api` |
| `ApiAccess::read()` | `GET` of the list and of each record |
| `create()`, `update()`, `delete()` | `POST`, `PATCH` and `DELETE` |
| `action::<A>()`, `bulk_action::<A>()` | `POST .../actions/{action}` for that action |
| `relation_manager::<M>()` | `POST` and `DELETE .../{key}/relationships/{relation}` |
| `without_fields([..])` | Nothing: keeps the columns out of every answer, search, filter, sort and sum, an admin's included |
| `description("..")` | Nothing: describes the resource in the OpenAPI document |

An operation that the resource doesn't open is a `404`, the answer of a resource that opens nothing, and a method that a path never takes is a `405` with `Allow`. Opening a resource to the API opens nothing to the MCP server, and `McpAccess` opens nothing here. An action, a bulk action or a relation manager that the resource doesn't declare fails the boot check, naming both. So does a resource that opens anything under the slug `actions`, `runs` or `search`, which the API's own paths take.

The token's scopes narrow each call: `read` for reads, `write` for creates, updates and relationships, `delete` for deletes, `actions` for actions. A missing scope is a `403` whose `WWW-Authenticate` names it (`error="insufficient_scope"`). The user's policies then decide each record, as on the pages.

## Read lists and records

`GET /admin/api/orders` reads the list as the table does, with the query string the panel's lists take: `search`, `sort=-total`, `filter[name]`, `page` or `cursor`, `per_page` up to 50, `group`, `read` for one of the table's tabs by name, and `summaries=true`. Each part must be one that the list offers the user, so an unknown filter, sort, group or tab is a `422` that names the parameter. The body is the framework's paginator, as `paginate` serializes it, with the rows of the table's projection in `data`, `groups` beside them when the page is grouped and `summaries` when the script asks for them.

`GET /admin/api/orders/10263` reads the order as its View page projects it, without the fields that `without_fields` keeps out. Its version token is its `ETag`, a strong, opaque tag; a read with `If-None-Match` that names it is a `304` with no body. A key outside the user's scope is a `404`, and an order whose policy denies `view` a `403`.

## Write with the record's version

`PATCH /admin/api/orders/10263` saves the body's fields alone through the resource's own update path, with its policy's `update`, the form's rules, its hooks and transaction, and its write events with the API as their origin, which the activity log reads as "via the API". The script sends the `ETag` it read:

```shell
curl -X PATCH https://shop.example.com/admin/api/orders/10263 \
  -H "Authorization: Bearer $SHOP_API_TOKEN" \
  -H 'If-Match: "WyIxMDI2MyIsM10"' \
  -H "Content-Type: application/json" \
  -d '{"notes": "Leave at the door"}'
```

Without `If-Match` the write is a `428`. With a tag of another version, nothing is written and the answer is a `412` whose `record` holds the order as it is now, with its `ETag`, which the script reads before it tries again. `If-Match: *` writes whatever the version, as RFC 9110 defines it. A resource built `without_version_check` sends no `ETag` and takes no `If-Match`. Invalid input is a `422` whose errors point at the body's fields with JSON Pointers, `/shipping_country`, and a field that the write doesn't take, an excluded one included, is a `422` at its own pointer.

`POST /admin/api/orders` creates through the resource's own create and answers `201` with the order, its `ETag` and its URL in `Location`. `DELETE` deletes as `DeleteAction` does, into the trash of a resource that soft-deletes, under the same preconditions as `PATCH`, and answers `204`.

## Run actions

`POST /admin/api/orders/actions/{action}` runs an action that `ApiAccess` opens, with `selection` and `input`:

```shell
curl -X POST https://shop.example.com/admin/api/orders/actions/mark-selected-as-shipped \
  -H "Authorization: Bearer $SHOP_API_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"selection": {"all": true, "read": "processing", "except": ["10270"]}, "input": {}}'
```

A bulk action takes `{ "keys": [..] }`, or `{ "all": true }` with the list's `filters`, `search` and `read` and the keys it leaves out in `except`, resolved as the table's "select all" resolves them, up to its `max_selectable_records`. A record action takes one key, and an action of the resource as a whole none. The action authorizes each record, validates its input and keeps to its rate limit as in its modal, and the answer lists one outcome per selected record, `succeeded`, `rejected`, `failed` or `notAttempted` with its reason, beside the action's data. Invalid input points under `/input`, and a selection the list can't resolve under `/selection`.

An action that [requires the version](../resources/stale-saves.md#cover-other-edit-paths) needs `If-Match` with the record's `ETag`, as a `PATCH` does; a bulk one takes one tag per selected record, so it takes keys rather than `all`. The call is the script's confirmation: an action's `requires_confirmation` asks the people in the panel, never a script. An action that answers with a file is a `406`.

## Follow a queued run

A [queued action](../actions/queued-actions.md) answers `202 Accepted` once its run is checked, with the run's URL in `Location`, `{panel}/api/runs/{id}`. `GET` there reads `{ "id", "action", "status", "progress" }`, its status `queued`, `finished` or `cancelled`, and once it ends, its outcome on each record in `records`. Only the user who started the run reads it, in the panel and under the tenant it runs in: anyone else's call is a `404`, and so is a run that started over a day ago.

## Link related records

`POST /admin/api/orders/10263/relationships/items` with `{ "keys": [..], "input": {..} }` links records through the relation manager's attach or associate, whichever it offers the user, with the join row's values of its attach form in `input`, and answers `204`. `DELETE` with `{ "keys": [..] }` unlinks them through its detach or dissociate and answers each record's outcome. The manager checks the order's `update` and the related resource's policy as on the order's edit page.

## Shape what scripts read and write

The table's and the View page's projections follow the pages. When an integration needs a shape that a change to a page leaves alone, give it a type of its own:

```rust,ignore {title="src/admin/resources/products.rs"}
use halogen::api::ApiAccess;

use crate::api::{ProductFeedItem, PriceUpdate};

impl ProductResource {
    /// The marketplace feed reads its own shape and writes prices alone.
    fn api() -> ApiAccess<Self> {
        ApiAccess::read()
            .update()
            .representation::<ProductFeedItem>()
            .input::<PriceUpdate>()
    }
}
```

`representation::<T>()` answers for each record with `T: Serialize + JsonSchema + From<&Product>`, whose JSON Schema describes it in the OpenAPI document. `input::<I>()` takes `I: Input + Into<FormData<Product>>` for writes, and the form's rules still validate the state it turns into. Neither reaches a record outside the user's scope or a field that the policy hides.

## Serve a panel without pages

A panel that only scripts or agents call needs no pages:

```rust,ignore {title="src/admin/mod.rs"}
use halogen::Panel;
use halogen::api::Api;

use crate::admin::resources::{OrderResource, ProductResource};
use crate::models::{AccessToken, User};
use crate::policies::AdminPolicy;

pub fn integrations() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .path("integrations")
        .without_ui()
        .access_tokens::<AccessToken>()
        .api(Api::new())
        .resource::<OrderResource>()
        .resource::<ProductResource>()
}
```

`without_ui` registers no login, root view, asset or Inertia route. A panel without UI that serves neither the API nor the MCP server fails the boot check, and so does one with a page, a widget, a navigation item or a renderer, which only a browser opens. Its resources declare their representation and input as above, and need no form or table.

## Tenants and nested resources

In a panel with [tenants](../tenancy/index.md) the API answers under each tenant, `/admin/{tenant}/api`, after the panel's membership check, and a record of another tenant is a `404`. A [nested resource](../resources/nested-resources.md) answers under its parent's records alone, `{panel}/api/{parent}/{parent_key}/{resource}`: the parent's scope and `view` come first, and a record under another parent is a `404`.

## Limits and origin

`Api::rate_limit(Limit::per_minute(300))` bounds the calls of each token and of each user across their tokens, 120 a minute by default, and `Api::write_rate_limit` the writes and actions among them, 30 by default. A call over either is a `429` problem with `Retry-After`. A call that a policy denies dispatches `AuthorizationDenied` with the origin `Api`, and each write's events carry the token's name as their client.

`Api::search()` serves the panel's global search at `GET /admin/api/search?search=`, over the resources whose reads are open, and `Api::action::<A>()` serves a page's header action at `POST /admin/api/actions/{action}`.

## Export the API description

`GET {panel}/api/openapi.json` serves an OpenAPI 3.1 document of what the panel opens: each resource's operations, their parameters, the JSON Schemas 2020-12 of their records and inputs from the same builders that the MCP server describes them with, the problem details of their errors and the bearer scheme. The `halogen:openapi` command writes the same document from the booted application, for a client generator or a check in CI:

```shell
laravel halogen:openapi
```

The [HTTP API reference](../../shared/http-api.md#openapi) describes the document.

## Test the API

`app.halogen().api(&user)` is a client over the panel's API that creates the user's token:

```rust,ignore {title="tests/api.rs"}
app.halogen()
    .api(&staff)
    .scopes([Scope::Read])
    .get::<OrderResource>("10263")
    .await
    .assert_ok();
```

[Test the HTTP API](../testing/http-api.md) asserts problems, preconditions and queued runs.

## See also

- Reference: [HTTP API requests and responses](../../shared/http-api.md)
- How-to: [Give clients access](access.md)
- Testing: [Test the HTTP API](../testing/http-api.md)
- Explanation: [One panel, three interfaces](../concepts/three-doors.md)
- How-to: [Serve an MCP server](mcp-server.md)
