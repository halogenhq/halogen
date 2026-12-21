---
title: Serve an HTTP API
description: Give scripts access to resource operations, protect writes with version checks and export the panel's OpenAPI document.
type: how-to
related:
  - shared/http-api
  - integrations/access
  - testing/http-api
  - integrations/mcp-server
prerequisites:
  - integrations
  - concepts/three-doors
---

Shop's warehouse lists pending orders, corrects delivery notes and ships selected orders. Its script acts as a staff member. Each call needs an open operation, a token with the right scope and permission from the user's policy. See [HTTP API requests and responses](../../shared/http-api.md) for the wire format.

## Enable the API

Register the [personal access token store](access.md) and pass `Api::new()` to `Panel::api`. This example serves React pages at `/admin` and the API at `/admin/api`. It keeps the customers, order items, catalog, translations and Stock alerts plugin. Only the orders open operations to scripts.

::include[../../../rust/examples/shop/docs/integrations/src/http_api.rs#integrations/http-api/1]{meta='title="src/admin/panel.rs"'}

Staff can issue tokens on the [account page](access.md#let-users-create-tokens). With `Panel::oauth`, a staff member can grant the script an [OAuth token](oauth.md) for the API's URL. The MCP server has [separate consent](oauth.md#keep-a-consent-per-server), so its tokens fail here. Without either token source, the panel fails to boot.

```text
its API accepts no credential: keep personal access tokens with `.access_tokens::<S>()`, or let clients ask for access with `.oauth::<S>()`
```

The API runs outside the session, CSRF and Inertia middleware. Each network, an IPv4 address or an IPv6 `/64`, gets 600 calls per minute. Bodies can reach 4 MiB. An authenticated request to an unknown path returns a `404` problem. The API never redirects to login.

A missing or invalid bearer token returns `401`. The `WWW-Authenticate` challenge points to `/.well-known/oauth-protected-resource/admin/api` and adds `error="invalid_token"` for a rejected token.

## Open a resource's operations

Import `halogen::api::ApiAccess`. Add `fn api() -> ApiAccess<Self>` beside `form` and `table` in the resource's `#[halogen::resource]` implementation of `ResourceHooks`. For a [record store](../../resources/record-stores.md), use `StoreHooks`. The orders already register both shipping actions and `ItemsRelationManager`.

::include[../../../rust/examples/shop/docs/integrations/src/http_api.rs#integrations/http-api/3]{meta='title="src/admin/orders.rs"'}

| Declaration                             | Effect                                                                                        |
| --------------------------------------- | --------------------------------------------------------------------------------------------- |
| `ApiAccess::none()`                     | Opens nothing. Omitting `api` has the same effect.                                            |
| `ApiAccess::read()`                     | Opens the list and individual records to `read`.                                              |
| `create()`, `update()`                  | Open `POST` and `PATCH` independently to `write`. An update accepts writable **Edit** fields. |
| `delete()`                              | Opens `DELETE` to `delete`.                                                                   |
| `action::<A>()`, `bulk_action::<A>()`   | Open `/{resource}/actions/{action}` to `actions`.                                             |
| `relation_manager::<M>()`               | Opens the manager's link and unlink operations to `write`.                                    |
| `without_fields([..])`                  | Excludes columns from responses, queries and form writes for every user.                      |
| `representation::<T>()`, `input::<I>()` | Set the [record and write types](#shape-what-scripts-read-and-write).                         |
| `description(..)`                       | Describes the resource in OpenAPI.                                                            |

Configure [AI access](resource-access.md) separately in `fn ai`. Opening one interface grants nothing through the other. Boot fails for a missing action, bulk action, `DeleteAction` or relation manager, or an open resource named `actions`, `runs` or `search`.

A closed operation returns `404`. A missing scope returns `403` with `error="insufficient_scope"` and the required scope in `WWW-Authenticate`. The user's policy still decides access to each record.

## Read lists and records

Send `GET /admin/api/orders?read=pending&sort=-total` for the **Pending** tab with the largest totals first. The list starts without default tabs, groups or filters. Read the table columns in `data` and follow `next_page_url` until it's `null`.

The [list parameters](../../shared/http-api.md#lists) include `search`, `filter[name]`, `group`, `page` and `cursor`. Grouping adds `groups`. Request `summaries=true` for `summaries` on a table that summarizes columns. `per_page` picks the largest offered size that fits, falling back to the smallest, with a cap of 50. An unavailable filter, sort, group, tab or lens returns `422` naming the parameter.

Read `GET /admin/api/orders/10263` by order number. A key outside the scope returns `404`. A denied `view` returns `403`. Even with `without_view_page`, the API checks `view` or, for a policy like `OrderPolicy` without `view`, `update`.

The record uses the **View** fields and respects visibility on the form, table and infolist, including `visible_for` and `visible_with`. Here `without_fields([Order::user_id])` hides who took the order, even from admins.

- Excluding the foreign key also excludes its relationship. The script can't read, search, filter, sort or group by that person's name.
- A closure could read an excluded field. Halogen omits computed columns and entries and uses the model's serialized attributes for the record's own values.
- Action outcomes omit titles. Global search skips the resource entirely.

Enable global search with `Api::new().search()`. `GET /admin/api/search?search={text}` searches eligible resources the user and token may read, up to 60 times per minute per user.

## Write with the record's version

Keep the `ETag` from the read, quotes included. Send it in `If-None-Match` to check for changes. A match returns `304`. To change only the notes, put the tag in `SHOP_ETAG` and send it in `If-Match`.

```shell
curl -i -X PATCH https://shop.example.com/admin/api/orders/10263 \
  -H "Authorization: Bearer $SHOP_API_TOKEN" \
  -H "If-Match: $SHOP_ETAG" \
  -H 'Content-Type: application/json' \
  -d '{"notes":"Leave at the door"}'
```

The write checks `update`, validates the form fields and runs the resource's hooks and [write events](../concepts/writes.md) in the transaction. Keep the saved record's tag for the next edit. A save that puts the order outside the user's reach returns `204`.

- A missing `If-Match` returns `428`. A stale tag returns `412`. Compare the returned `record` with the intended change before retrying with its `ETag`.
- `If-Match: *` accepts the current version. With `without_version_check`, the resource sends no tag and requires none.
- A failed rule or unwritable form field returns `422` with a [pointer](../../shared/http-api.md#errors) such as `/shipping_country`.

With `create()`, post to the collection for `201`, the URL in `Location` and the record if readable. A required upload or required excluded field prevents creation with `422`. With `delete()`, send `DELETE` with the same precondition as a patch. It runs **Delete** and returns `204`. A soft delete moves the record to the trash.

## Run actions

This call ships every processing order except 10310.

```shell
curl -X POST https://shop.example.com/admin/api/orders/actions/mark-selected-as-shipped \
  -H "Authorization: Bearer $SHOP_API_TOKEN" \
  -H 'Content-Type: application/json' \
  -d '{"selection":{"all":true,"read":"processing","except":["10310"]},"input":{}}'
```

Send `selection.keys` for explicit route keys. A record action takes one key. Omit `selection` for the whole resource. For bulk runs, `all: true` takes optional `filters`, `search`, `read` and `except`. The limit is `max_selectable_records` for synchronous runs and 100,000 records for queued runs.

A [versioned bulk action](../../resources/lifecycle-hooks.md#stale-saves) requires explicit keys. Send each record's tag in `If-Match`. A versioned single-record action needs its tag too.

The action checks each record's authorization, validates `input` and applies its rate limit. Errors point under `/input` or `/selection`. Read `data` and check every [outcome](../../shared/http-api.md#actions) in `records` for `succeeded`, `rejected`, `failed` or `notAttempted`.

The call satisfies `requires_confirmation`. The API refuses a resource action with `requires_password_confirmation` (`423`) or a declared file download (`406`) before it runs.

## Follow a queued run

A [queued action](../actions/queued-actions.md) on a resource or page returns `202`. The panel registers the run route when at least one resource opens an action. Follow `Location` with `GET /admin/api/runs/{id}`. Check `action`, `progress` and `status` (`queued`, `finished` or `cancelled`). Read each outcome in `records` once the run produces them.

Only the user who started the run can follow it, in the same panel and tenant, for one day. Other users get `404`.

## Link related records

`relation_manager` exposes the operations the [manager](../../resources/relation-managers.md) offers. Shop's items manager offers no linking or unlinking, so both requests return `403`.

With attach or associate enabled, send `keys` to `POST /admin/api/orders/10263/relationships/items`. The manager checks `update` on the order and the policy for each related record. Success returns `204`. A record the manager can't link gives `422` at `/keys`.

For an attach with a [`join_row_form`](../../resources/relation-managers.md#show-the-join-rows-columns), send join row values in `input`. Check pointers such as `/input/lead_time_days`. Send `DELETE` with `keys` to detach or dissociate and read each outcome.

## Shape what scripts read and write

Give the marketplace a stable feed of SKU, name, price and availability, even when the table or **View** fields change. Allow price updates alone. Enable the `derive` feature of `schemars` and define both types beside `ProductResource`.

::include[../../../rust/examples/shop/docs/integrations/src/http_api.rs#integrations/http-api/feed]{meta='title="src/admin/products.rs"'}

Import `halogen::api::ApiAccess` and select both types in `ProductResource`.

::include[../../../rust/examples/shop/docs/integrations/src/http_api.rs#integrations/http-api/6]{meta='title="src/admin/products.rs"'}

`representation::<T>()` requires `Serialize`, `JsonSchema` and `From<&Product>`. OpenAPI uses `T`'s schema for rows and records. The list skips records the user may list but can't view. Halogen removes hidden fields by name. Keep sensitive values out of the conversion too.

`input::<I>()` requires `Input` and `Into<FormData<Product>>`. A `PATCH` must supply the required members of `I`. `PriceUpdate` rejects unknown members and maps only `price` into the form. A body that fails deserialization returns `400`. Field and form validation failures return `422`. Neither type grants access beyond the policy and `ApiAccess`.

## Serve a resource without pages

The marketing platform issues Shop's coupons for one store at a time. Keep the [coupon policy and tenant ownership](../../users-and-access/tenancy.md#own-records-through-a-tenant-key). Replace `form` and `table` with `representation` and `input`.

::include[../../../rust/examples/shop/docs/integrations/src/http_api.rs#integrations/http-api/10]{meta='title="src/admin/resources/coupons.rs"'}

The resource's browser URLs return `404`. The sidebar, global search and create menu omit it. The API, MCP server and application code read coupons as `CouponCode`.

`IssuedCoupon` derives `Input`, `Validate` and `Fill` as a [fill struct](https://laravel.com/rust/docs/0.x/models#fill-structs). The store supplies `store_id`. Each create or update checks the policy. Halogen validates the struct's rules and the resource's [`rules`](../../users-and-access/authorization.md), decodes the input and fills the record. Create and save hooks receive that input. The write event reports changes to the representation's fields, so include only values clients may read.

A fill struct writes every declared field. Supply both `code` and `percent_off` on create and update. OpenAPI requires both on `PATCH`. Without `input`, opening create or update fails the boot check. So does `ApiAccess::input`, which fills a form that the resource doesn't have.

The resource macro rejects `form` without `table`, and page hooks on a resource without pages.

```text
a resource without pages has nothing for `infolist` to build or word: remove it
```

## Serve a panel without pages

Register `integrations()` for a service that serves orders and the product feed at `/integrations/api`. The resources keep their own access declarations, policies and scopes.

::include[../../../rust/examples/shop/docs/integrations/src/http_api.rs#integrations/http-api/7]{meta='title="src/admin/integrations.rs"'}

`Panel::without_ui` omits login, assets, the root view and Inertia routes. Serve the API, an [MCP server](mcp-server.md) or both. The boot check rejects pages, widgets, navigation, user menu items, browser account features and a renderer. It also rejects `Api::search` because results lead to pages.

```text
it has no UI, so no renderer draws it: drop `.renderer::<R>()`, or drop `without_ui()`
```

## Run an action on no record

Expose an action with `Api::action::<A>()`. Call `POST /admin/api/actions/{action}` with the panel-wide `actions` scope. The action checks the user.

- A page header action also checks the page's `authorize`.
- A [`PanelAction`](../actions/reference.md#the-traits) runs without a page or record. Register it with `Panel::action::<A>()`. On a panel without pages, this endpoint serves only panel actions.

Boot requires each exposed name to resolve to exactly one page or the panel. A registered panel action must open through the API, MCP server or assistant.

## Tenants and nested resources

A [tenant panel](../../users-and-access/tenancy.md) serves `/admin/{tenant}/api` or `/admin/api` on the tenant's host. Missing membership, a [token restricted to other tenants](access.md#limit-a-token-to-some-tenants) and another tenant's record all give `404`.

Call a [nested resource](../../resources/relation-managers.md#nested-resources) at `/admin/api/{parent}/{parent_key}/{resource}`. Halogen checks the parent's scope and `view` first. A child under the wrong parent returns `404`.

## Limits and origin

Each user gets 120 calls per minute across tokens, including up to 30 writes and action calls. Set `Api::rate_limit` and `Api::write_rate_limit` with `laravel::rate_limit::Limit`. After `429`, wait for `Retry-After`.

[Write events](../reference/events.md#write-events) and `AuthorizationDenied` on a policy refusal carry `Origin::Api`. It holds the credential ID and the personal token's name or OAuth client's name. The [activity log](../../resources/activity-log.md#understand-recorded-events) shows “Olivia Martin via the API”.

## Export the API description

Read `GET /admin/api/openapi.json` or export the same [OpenAPI 3.1 document](../../shared/http-api.md#openapi) from the booted application for client generation or CI.

```shell
laravel halogen:openapi --panel admin --output openapi.json
```

Omit `--output` for standard output. Specify `--panel` when several panels serve APIs. The default row and record schemas use the Rust types of the columns they show. If `serde` changes a column's JSON shape, supply a [representation](#shape-what-scripts-read-and-write) with its own schema.

## Test the API

Use [Shop's test setup](../testing/set-up.md) to serve the example panel. The first request through `api(&staff)` creates a personal token with `Scope::Read` unless `scopes` sets other grants. This test creates an order and reads it through `OrderResource` by number.

::include[../../../rust/examples/shop/docs/integrations/tests/samples/http_api.rs#integrations/http-api/9]{meta='title="tests/api.rs"'}

Enable `contract-checks` to validate list pages, search results, action results and runs. The [API problem assertions](../testing/http-api.md#assert-preconditions-and-problems) also validate problem bodies with that feature.

## See also

- [Test the HTTP API](../testing/http-api.md) covers stale tags, rejected input and queued actions.
- [One panel, three interfaces](../concepts/three-doors.md) explains how the interfaces share policies.
- [Stale saves](../../resources/lifecycle-hooks.md#stale-saves) explains how to choose a version column.
