---
title: Serve an HTTP API
description: Open chosen resource operations to scripts as JSON over HTTP, with personal access or OAuth tokens, ETag preconditions, problem details and an OpenAPI document.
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

Shop's warehouse runs a script that lists pending orders, ships a selection and corrects delivery notes. It sends a staff member's [personal access token](access.md), or a token that a staff member let it have through [OAuth](oauth.md), and an operation runs when the resource opens it and the user's policy allows it. [HTTP API requests and responses](../../shared/http-api.md) holds the wire format.

## Enable the API

Give the panel a token store and pass `Api::new()` to `Panel::api`. This panel keeps its React pages over the orders and the customers, and serves the API beside them.

::include[../../../rust/examples/shop/samples/roadmap/integrations/http-api.rs#integrations/http-api/1]{meta='title="src/admin/mod.rs"'}

Its orders answer at `/admin/api/orders`, and one order at `/admin/api/orders/{key}`. In a panel with tenants the API is at `{panel}/{tenant}/api`. An unknown path below it answers a 404 problem.

API routes run outside the panel's session, CSRF and Inertia middleware. Each address may send 600 calls a minute, with bodies of up to 4 MB. The API takes the personal access tokens that staff create on [the account page](access.md#let-users-create-tokens). With the panel's [OAuth server](oauth.md), it also takes the tokens issued for its own URL, and none of those for the [MCP server](mcp-server.md). A panel with neither fails its boot check:

```text
its API accepts no credential: keep personal access tokens with `.access_tokens::<S>()`, or let clients ask for access with `.oauth::<S>()`
```

A call without a working token gets a 401. Its `WWW-Authenticate` challenge names the API's metadata, at `/.well-known/oauth-protected-resource/admin/api`, which names the panel's authorization server when it has one.

## Open a resource's operations

A resource opens nothing until it declares `fn api() -> ApiAccess<Self>`, beside `form` and `table` in its `#[halogen::resource]` implementation. A resource over a [record store](../resources/record-stores.md) declares it in its `StoreHooks`. This one belongs to the orders, with both shipping actions and `ItemsRelationManager` in scope.

::include[../../../rust/examples/shop/samples/roadmap/integrations/http-api.rs#integrations/http-api/3]{meta='title="src/admin/resources/orders.rs"'}

Scripts read the orders, update them and run both shipping actions, and none learns who on the team took an order, since `without_fields` names `Order::user_id`. `update` opens the fields of the resource's form. [Declare an input](#shape-what-scripts-read-and-write) to take fewer.

| Setter | Effect |
|---|---|
| `ApiAccess::none()` | Opens nothing. |
| `ApiAccess::read()` | Opens the list and the record. |
| `create()`, `update()`, `delete()` | Opens `POST`, `PATCH` or `DELETE`, each on its own. |
| `action::<A>()`, `bulk_action::<A>()` | Opens the action at `/actions/{action}`. |
| `relation_manager::<M>()` | Opens the manager's link and unlink. |
| `without_fields([..])` | Keeps columns from every script's results, search, filters, sorts, groups and summaries. |
| `description(..)` | Describes the resource in the OpenAPI document. |

What AI clients reach is declared apart, in [`fn ai`](mcp-server.md#choose-what-each-resource-opens), so opening one interface opens nothing in the other. The boot check refuses an access that opens an action, a delete or a relation manager that the resource lacks. It also refuses a resource whose slug is `actions`, `runs` or `search`, which are the API's own paths.

A token needs `read` to read, `write` to create, update and link, `delete` to delete and `actions` to run an action. A missing scope gets a 403 with `insufficient_scope`. The user's policy then decides on each record.

## Read lists and records

`GET /admin/api/orders?read=pending` reads Shop's pending tab. A list takes `search`, `sort=-total`, `filter[name]`, `group` and `summaries=true`, with `page` or `cursor` and one of the table's page sizes in `per_page`, 50 at most. Naming a filter, sort, group or tab that the list doesn't offer gets a 422.

Each item of `data` holds the table's columns. A grouped list adds `groups`, and `summaries=true` adds the `summaries` of the columns that the table sums up.

`GET /admin/api/orders/10263` returns the View page's fields. Its `ETag` is the order's version: keep it as it comes, quotes included. Sent back in `If-None-Match`, it gets a 304 while the order hasn't changed. A key outside the user's scope gets a 404, and a refused `view` a 403. The policy alone decides: a resource with `without_view_page` still answers its records.

`without_fields` also closes the ways around a kept-out column:

- A foreign key takes its relationship along. Without `user_id`, no script reads that person's name, or searches, filters, sorts or groups by it.
- A closure may read any column, so computed columns and entries leave the results. A record's values come as its model serializes them.
- A run's outcomes carry no title, and the API's search passes over the resource.

## Write with the record's version

To correct an order's notes, send that field alone, with the tag from the read in `If-Match`.

```shell
curl -X PATCH https://shop.example.com/admin/api/orders/10263 \
  -H "Authorization: Bearer $SHOP_API_TOKEN" \
  -H 'If-Match: "WyIxMDI2MyIsM10"' \
  -H "Content-Type: application/json" \
  -d '{"notes": "Leave at the door"}'
```

The write checks `update`, validates, and runs the resource's hooks in its transaction. Its [write events](../concepts/writes.md) name the API as their origin. The response carries the tag for the next edit.

- Without `If-Match`, the call gets a 428. With a stale tag it gets a 412 that holds the current `record` and its `ETag`.
- `If-Match: *` writes over any version. A resource with `without_version_check` sends no tag and asks for none.
- An invalid or kept-out value gets a 422 whose errors point at their fields, as in `/shipping_country`.

With `create`, a `POST` to the list returns a 201 with the record's URL in `Location`, and the record itself when the user may read it. With `delete`, a `DELETE` takes the same preconditions and returns a 204. A soft-deleting resource moves the record to the trash.

## Run actions

`POST /admin/api/orders/actions/{action}` takes a `selection` and an `input`. This call ships every processing order but 10270.

```shell
curl -X POST https://shop.example.com/admin/api/orders/actions/mark-selected-as-shipped \
  -H "Authorization: Bearer $SHOP_API_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"selection": {"all": true, "read": "processing", "except": ["10270"]}, "input": {}}'
```

| Action | `selection` |
|---|---|
| Bulk | `keys`, or `all` with the list's `filters`, `search` and `read`, less the keys of `except`, up to the table's `max_selectable_records` |
| Of one record | One key in `keys` |
| Of the resource | None |

Each record is authorized, the input is validated and the action's rate limit applies. The response holds the action's data and one outcome a record: `succeeded`, `rejected`, `failed` or `notAttempted`. A validation error points under `/input` or `/selection`.

A [versioned action](../resources/stale-saves.md#cover-other-edit-paths) needs `If-Match`, with one tag for each key in bulk. `requires_confirmation` asks the panel's users alone, since the call is the confirmation. An action that returns a file gets a 406, and one with `requires_password_confirmation` a 423.

## Follow a queued run

A [queued action](../actions/queued-actions.md) gets a 202 with its run's URL in `Location`. `GET {panel}/api/runs/{id}` returns the run's action, progress and status, `queued`, `finished` or `cancelled`. An ended run lists each record's outcome in `records`.

The run answers its own user, in the panel and tenant where it started, for a day. Anyone else gets a 404.

## Link related records

`relation_manager` opens what the [relation manager](../resources/relation-managers.md) itself offers. Shop's items manager has neither an associate nor a dissociate action, so it answers a 403 until you add one.

`POST /admin/api/orders/10263/relationships/items` then links the records in `keys`. It checks the order's `update` and the related records' policy, and returns a 204. An attach form's values go in `input`. `DELETE` with `keys` unlinks the records and returns each one's outcome.

## Shape what scripts read and write

A marketplace's feed needs a shape that outlives changes to the table and the View page. Put this `api` method in `ProductResource`'s implementation, with `ProductFeedItem` and `PriceUpdate` from your `crate::api` module.

::include[../../../rust/examples/shop/samples/roadmap/integrations/http-api.rs#integrations/http-api/6]{meta='title="src/admin/resources/products.rs"'}

`representation::<T>()` needs `Serialize`, `JsonSchema` and `From<&Product>`. A list builds its representations from one query a page, and leaves out a record that the user may list but not view.

`input::<I>()` needs `Input` and `Into<FormData<Product>>`. `PriceUpdate` maps the prices alone, and the form's rules validate what it maps. Neither type widens what the user's policies and the access allow.

## Serve a panel without pages

A service of its own returns a panel from `integrations`. `path("integrations")` serves it at `/integrations/api`, over the orders and the products with the accesses that they declare.

::include[../../../rust/examples/shop/samples/roadmap/integrations/http-api.rs#integrations/http-api/7]{meta='title="src/admin/mod.rs"'}

`Panel::without_ui` leaves out the login, the assets, the root view and the Inertia routes. Policies and scopes stay. Such a panel serves the API, an MCP server or both, and its boot check refuses a renderer, a page, a widget or a navigation item.

## Run an action on no record

`Api::action::<A>()` opens an action of the panel at `POST /admin/api/actions/{action}`, under that action's own authorization:

- A page's header action, which also asks the page's `authorize`.
- A [`PanelAction`](../actions/placing-actions.md), which runs for the user on no record and no page. Add it with `Panel::action::<A>()`, the one kind that a panel without pages can have.

The boot check refuses an action that the API opens and the panel lacks, and one that the panel adds and neither the API nor the MCP server opens.

## Tenants and nested resources

A [tenant panel](../tenancy/index.md) checks the user's membership at `/admin/{tenant}/api`, and another tenant's record gets a 404.

A [nested resource](../resources/nested-resources.md) is at `{panel}/api/{parent}/{parent_key}/{resource}`, after its parent's scope and `view`. A child of another parent gets a 404.

## Limits and origin

A user gets 120 calls a minute across their tokens, of which 30 may write or run an action. `Api::rate_limit` and `Api::write_rate_limit` change each, and a call past either gets a 429 with `Retry-After`.

A script's writes dispatch the panel's own [write events](../reference/events.md#write-events), and a policy's refusal dispatches `AuthorizationDenied`. Their origin is `Origin::Api`, whose `client` is the personal access token's name or the OAuth client's registered name, and whose `token` is the credential's ID. The [activity log](../resources/activity-log.md) shows such a write as “Olivia Martin via the API”.

`Api::search` opens `GET /admin/api/search?search=` over the resources that the token and the user may read.

## Export the API description

`GET {panel}/api/openapi.json` returns the [OpenAPI 3.1 document](../../shared/http-api.md#openapi) of every open operation. `halogen:openapi` prints it from the booted application, for a client generator or CI.

```shell
laravel halogen:openapi
```

The document gives a list's rows and a record the Rust types of the columns that they show. Where the model's `serde` attributes write a column in another form, give the resource a [representation](#shape-what-scripts-read-and-write), whose schema is its own.

## Test the API

`api(&staff)` creates a token for a staff member in a test. This one holds `Scope::Read` alone and reads order 10263 through `OrderResource`.

::include[../../../rust/examples/shop/samples/roadmap/integrations/http-api.rs#integrations/http-api/9]{meta='title="tests/api.rs"'}

With the test kit's `contract-checks` feature, it also checks each page of records, action result and run against the wire contract. [Test the HTTP API](../testing/http-api.md) covers refused input, stale tags and queued actions.

## See also

- Reference: [HTTP API requests and responses](../../shared/http-api.md)
- How-to: [Give clients access](access.md)
- Testing: [Test the HTTP API](../testing/http-api.md)
- Explanation: [One panel, three interfaces](../concepts/three-doors.md)
- How-to: [Serve an MCP server](mcp-server.md)
