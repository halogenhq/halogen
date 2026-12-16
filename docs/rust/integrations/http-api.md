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

Let a warehouse script list the pending orders, ship a selection and correct a delivery note. The script sends a staff member's [personal access token](access.md), and each operation needs both the resource's exposure and the user's policy. [HTTP API requests and responses](../../shared/http-api.md) describes the wire format.

## Enable the API

Register the token store and pass `Api::new()` to `Panel::api`. This `panel` function keeps the React pages of a panel with orders and customers, and adds the API beside them.

::include[../../../rust/examples/shop/samples/roadmap/integrations/http-api.rs#integrations/http-api/1]{meta='title="src/admin/mod.rs"'}

The API lives at `{panel}/api`, or `{panel}/{tenant}/api` under a tenant. Shop's orders are at `/admin/api/orders`, and one order at `/admin/api/orders/{key}`. An unknown path gets a 404 problem.

The API's middleware allows each address 600 calls a minute and bodies of up to 4 MB. A request authenticates with its bearer credential, outside the panel's session, CSRF and Inertia middleware. An OAuth token for the [MCP server](mcp-server.md) is bound to that server's URL, so the API takes personal access tokens alone, which staff create on [the account page](access.md#let-users-create-tokens) whether or not the panel serves an MCP server. Without their store, the panel fails its boot check:

```text
its API takes personal access tokens, which the panel keeps none of: add `.access_tokens::<S>()`, with the model that `halogen:install --ai` writes
```

A missing or invalid credential gets a 401. Its `WWW-Authenticate` challenge points to `/.well-known/oauth-protected-resource/admin/api`, the resource's metadata with its scopes.

## Open a resource's operations

A resource starts closed to the HTTP API. `fn api() -> ApiAccess<Self>` goes beside `form` and `table` in the resource's `#[halogen::resource]` implementation, and a resource over a [record store](../resources/record-stores.md) declares it in its `StoreHooks` the same way. For orders, import both shipping actions and `ItemsRelationManager`.

::include[../../../rust/examples/shop/samples/roadmap/integrations/http-api.rs#integrations/http-api/3]{meta='title="src/admin/resources/orders.rs"'}

The warehouse reads orders, updates them and runs the shipping actions, and `Order::user_id` stays private. `update` opens the fields that the resource's form writes. To take a narrower input, [define a type of its own](#shape-what-scripts-read-and-write).

| Setter | Effect |
|---|---|
| `ApiAccess::none()` | Closes every operation. |
| `ApiAccess::read()` | Opens the list and the record. |
| `create()`, `update()`, `delete()` | Opens `POST`, `PATCH` and `DELETE`, each on its own. |
| `action::<A>()`, `bulk_action::<A>()` | Opens the action under `/actions/{action}`. |
| `relation_manager::<M>()` | Opens the manager's link and unlink operations. |
| `without_fields([..])` | Keeps columns from the results, the search, the filters, the sorts, the groups and the summaries, for every user. |
| `description(..)` | Describes the resource in the OpenAPI document. |

The API's exposure is apart from `McpAccess`. The boot check refuses an action, a delete or a relation manager that the exposure opens and the resource doesn't have. The API keeps the slugs `actions`, `runs` and `search` for its own paths.

A closed operation gets a 404, and a method that the path doesn't take a 405 with `Allow`. A token needs `read` for reads, `write` for creates, updates and relationships, `delete` for deletes and `actions` for runs, and a missing scope gets a 403 with `insufficient_scope`. The user's policy still decides each record.

## Read lists and records

`GET /admin/api/orders?read=pending` reads Shop's pending tab. The list takes `search`, `sort=-total`, `filter[name]`, `group` and `summaries=true`, with `page` or `cursor` and a `per_page` that the table offers, of at most 50. A filter, sort, group or tab that the list doesn't offer gets a 422 that names the parameter.

The paginator's `data` holds the table's projection, `groups` the groups of a grouped list and `summaries` the summaries that the request asked for.

`GET /admin/api/orders/10263` returns the View page's projection without the kept-out fields. A foreign key takes its relationship along: without `user_id`, no script reads the user's name, or searches, filters, sorts or groups by it. Keep the strong `ETag` as it comes, quotes included: a matching `If-None-Match` gets a 304 with no body. A key outside the user's scope gets a 404, and a refused `view` a 403.

A closure may read any column, and Halogen can't tell which, so a resource with `without_fields` gives its scripts no value that its own code computes. Computed columns and entries leave its results, and a record's values come as its model serializes them, beside the entries of the relationships that stay. A run's outcomes, queued or not, carry no title, and the API's search leaves the resource out, since a match would tell a hidden value.

## Write with the record's version

To correct the notes, send that field alone, with the tag of the read in `If-Match`.

```shell
curl -X PATCH https://shop.example.com/admin/api/orders/10263 \
  -H "Authorization: Bearer $SHOP_API_TOKEN" \
  -H 'If-Match: "WyIxMDI2MyIsM10"' \
  -H "Content-Type: application/json" \
  -d '{"notes": "Leave at the door"}'
```

The resource checks `update` and runs its validation, hooks and transaction, and its [write events](../concepts/writes.md) name the API as their origin. Keep the tag that the response returns for the next edit.

- A request without a precondition gets a 428. A stale tag gets a 412 with the current `record` and its `ETag`, to review before a retry.
- `If-Match: *` takes any version of a record that exists. A resource with `without_version_check` sends no tag and asks for no precondition.
- An invalid or kept-out input gets a 422 whose errors point at their fields, as `/shipping_country`.

When creation is open, a `POST` to the list returns a 201 with `Location` and, where the user may read it, the record and its tag. An open `DELETE` takes the update's preconditions and returns a 204. `DeleteAction` moves a soft-deleting resource's record to the trash.

## Run actions

`POST /admin/api/orders/actions/{action}` takes a `selection` and an `input`. This request ships every processing order but 10270.

```shell
curl -X POST https://shop.example.com/admin/api/orders/actions/mark-selected-as-shipped \
  -H "Authorization: Bearer $SHOP_API_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"selection": {"all": true, "read": "processing", "except": ["10270"]}, "input": {}}'
```

A bulk action takes `keys`, or `all` with the list's `filters`, `search` and `read` and the exceptions in `except`, up to the table's `max_selectable_records`. A record action takes one key, and a resource action none.

Halogen authorizes each record, validates the input and applies the action's rate limit. The response holds the action's data and each record's outcome, `succeeded`, `rejected`, `failed` or `notAttempted`, with its reason where it has one. Errors point under `/input` or `/selection`.

A [versioned action](../resources/stale-saves.md#cover-other-edit-paths) needs `If-Match`, and a versioned bulk action explicit keys with one tag each. The request is the confirmation, since `requires_confirmation` asks panel users alone. An action that answers with a file gets a 406.

## Follow a queued run

A [queued action](../actions/queued-actions.md) answers 202 with its run's URL in `Location`. `GET {panel}/api/runs/{id}` gives the run's ID, action, progress and status, which is `queued`, `finished` or `cancelled`, and an ended run's `records`, with each record's outcome.

The user who started the run reads it in the same panel and tenant, and any other caller gets a 404, as everyone does a day later.

## Link related records

`relation_manager` opens the operations that the [relation manager](../resources/relation-managers.md) has: Shop's items manager links nothing until it has an associate or a dissociate action, and a missing one gets a 403.

With linking open, `POST /admin/api/orders/10263/relationships/items` takes `keys`. The manager checks the order's `update` and the related records' policy, and a successful attach or associate returns a 204. An attach form's join row takes its values from `input`. A `DELETE` with `keys` detaches or dissociates and reports each record's outcome.

## Shape what scripts read and write

A marketplace's feed keeps its shape when the table or the View page changes. Import `ProductFeedItem` and `PriceUpdate` from your `crate::api` module, and put this `api` method in `ProductResource`'s annotated implementation.

::include[../../../rust/examples/shop/samples/roadmap/integrations/http-api.rs#integrations/http-api/6]{meta='title="src/admin/resources/products.rs"'}

`representation::<T>()` needs `Serialize`, `JsonSchema` and `From<&Product>`, and its schema describes the feed in the OpenAPI document. A list reads the records of its page in one query to build their representations, and leaves out a record that the user may list but not view.

`input::<I>()` needs `Input` and `Into<FormData<Product>>`, so `PriceUpdate` maps the prices alone and the resource validates the form's state that it gives. Both types respect the records' scopes and the fields' access as the resource's pages do.

## Serve a panel without pages

For a service of its own, return a `Panel<User>` from `integrations`. `path("integrations")` puts its API under `/integrations/api`, and it registers orders and products with their exposures.

::include[../../../rust/examples/shop/samples/roadmap/integrations/http-api.rs#integrations/http-api/7]{meta='title="src/admin/mod.rs"'}

`Panel::without_ui` leaves out the login, the assets, the root view and the Inertia routes. The resources' policies and scopes stay, and explicit input and representation types describe the script's data.

The panel serves the API, an MCP server or both. A renderer, a page, a widget or a navigation item fails its boot check.

## Tenants and nested resources

A [tenant panel](../tenancy/index.md) checks membership at `/admin/{tenant}/api`, and a record of another tenant gets a 404.

A [nested resource](../resources/nested-resources.md) lives under `{panel}/api/{parent}/{parent_key}/{resource}`. Halogen applies the parent's scope and its `view` check first, and a child of another parent gets a 404.

## Limits and origin

A token gets 120 calls a minute, and so does each user across their tokens. Writes and actions have a second limit of 30 a minute. `Api::rate_limit` and `Api::write_rate_limit` set each, and a call past either gets a 429 with `Retry-After`.

A policy's refusal dispatches `AuthorizationDenied` with the origin `Api`, and the write events name the token as the client.

`Api::search` opens `GET /admin/api/search?search=` across the resources that the user reads. `Api::action::<A>()` opens a page's header action at `POST /admin/api/actions/{action}`.

## Export the API description

`GET {panel}/api/openapi.json` returns the [OpenAPI 3.1 document](../../shared/http-api.md#openapi): the open operations, their parameters, the records' and inputs' schemas, the bearer authentication and the problem responses. The booted application exports the same document for a client generator or CI.

```shell
laravel halogen:openapi
```

## Test the API

In a test with a staff user, `api(&staff)` creates a credential. Limit it to `Scope::Read` and read order 10263 through `OrderResource`.

::include[../../../rust/examples/shop/samples/roadmap/integrations/http-api.rs#integrations/http-api/9]{meta='title="tests/api.rs"'}

`assert_ok` checks the read. [Test the HTTP API](../testing/http-api.md) covers rejected input, stale tags and queued actions.

## See also

- Reference: [HTTP API requests and responses](../../shared/http-api.md)
- How-to: [Give clients access](access.md)
- Testing: [Test the HTTP API](../testing/http-api.md)
- Explanation: [One panel, three interfaces](../concepts/three-doors.md)
- How-to: [Serve an MCP server](mcp-server.md)
