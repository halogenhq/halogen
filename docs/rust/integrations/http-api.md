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

Shop's warehouse runs a script that lists pending orders, ships a selection and corrects delivery notes. The script sends a staff member's [personal access token](access.md), or a token that a staff member granted it through [OAuth](oauth.md), and acts as that user. A call runs when the resource opens the operation, the token's scopes cover it and the user's policy allows it. [HTTP API requests and responses](../../shared/http-api.md) holds the wire format.

## Enable the API

Give the panel a token store and pass `Api::new()` to `Panel::api`. This panel keeps its React pages over the orders and the customers, and serves the API beside them.

::include[../../../rust/examples/shop/samples/roadmap/integrations/http-api.rs#integrations/http-api/1]{meta='title="src/admin/mod.rs"'}

The API answers at `/admin/api`, outside the panel's session, CSRF and Inertia middleware. Each network, an IPv4 address or an IPv6 `/64`, may send 600 calls a minute, with bodies of up to 4 MB. An unknown path below the API answers a `404` problem, never the login page.

The API takes the personal access tokens that staff create on [the account page](access.md#let-users-create-tokens). With the panel's OAuth server, it also takes the tokens issued for the API's own URL, but none of the MCP server's, since each server keeps [a consent of its own](oauth.md#keep-a-consent-per-server). A panel that takes neither kind of token fails its boot check:

```text
its API accepts no credential: keep personal access tokens with `.access_tokens::<S>()`, or let clients ask for access with `.oauth::<S>()`
```

A call without a working token gets a `401`. Its `WWW-Authenticate` challenge names the API's metadata, at `/.well-known/oauth-protected-resource/admin/api`, and adds `error="invalid_token"` for a token that the API doesn't take.

## Open a resource's operations

A resource opens nothing until it declares `fn api() -> ApiAccess<Self>`, beside `form` and `table` in its `#[halogen::resource]` implementation. A resource over a [record store](../resources/record-stores.md) declares it in its `StoreHooks`. This one belongs to the orders, with both shipping actions and `ItemsRelationManager` in scope.

::include[../../../rust/examples/shop/samples/roadmap/integrations/http-api.rs#integrations/http-api/3]{meta='title="src/admin/resources/orders.rs"'}

Scripts read and update the orders and run both shipping actions. None of them learns who on the team took an order, since `without_fields` names `Order::user_id`. `update` opens the fields that the user may write on the Edit page. [Declare an input](#shape-what-scripts-read-and-write) to take fewer.

| Method | Effect |
|---|---|
| `ApiAccess::none()` | Opens nothing, as a resource without `fn api` does. |
| `ApiAccess::read()` | Opens the list and the record. |
| `create()`, `update()`, `delete()` | Opens `POST`, `PATCH` or `DELETE`, each on its own. |
| `action::<A>()`, `bulk_action::<A>()` | Opens the action at `/actions/{action}`. |
| `relation_manager::<M>()` | Opens the manager's links. |
| `without_fields([..])` | Keeps columns out of every answer and every query, whoever asks. |
| `representation::<T>()`, `input::<I>()` | Replaces the shape of a record and of a write. |
| `description(..)` | Describes the resource in the OpenAPI document. |

What AI clients reach is declared apart, in [`fn ai`](resource-access.md), so opening one interface opens nothing in the other. An operation that the access doesn't open answers `404`. The boot check refuses an access that opens an action, a bulk action, a delete or a relation manager that the resource doesn't have. It also refuses an open resource whose slug is `actions`, `runs` or `search`, the API's own paths.

A token needs `read` to read, `write` to create, update and link, `delete` to delete and `actions` to run an action. A missing scope gets a `403` whose challenge says `error="insufficient_scope"` and names the scope. The user's policy then decides on each record.

## Read lists and records

`GET /admin/api/orders?read=pending` reads Shop's **Pending** tab. A list takes `search`, `sort=-total`, `filter[name]`, `group` and `summaries=true`, with `page` or `cursor`. A script starts without the list's default tab, group and filters. `per_page` takes the largest of the table's page sizes that fits the request, 50 at most. A filter, sort, group, tab or lens that the list doesn't offer gets a `422` that names the parameter.

Each item of `data` holds the table's columns. A grouped list adds `groups`, and `summaries=true` adds `summaries`.

`GET /admin/api/orders/10263` returns the View page's fields. Its `ETag` is the order's version: keep it as it comes, quotes included. Sent back in `If-None-Match`, it gets a `304` while the order hasn't changed. A key outside the user's scope gets a `404`, and a refused `view` a `403`. The policy alone decides, so a resource with `without_view_page` still answers its records.

A record leaves out what the panel hides from the user: a field that the form, the table or the View page hides, and an entry whose `visible_for` or `visible_with` refuses the record. `without_fields` also closes the ways around a kept-out column:

- A foreign key takes its relationship along. Without `user_id`, no script reads that person's name, or searches, filters, sorts or groups by it.
- A closure may read any column, so computed columns and entries leave the answers. A record's values come as its model serializes them.
- A run's outcomes carry no title, and the API's search passes over the resource.

`Api::search` serves `GET /admin/api/search?search=`, the global search over the resources that the token and the user may read, 60 times a minute for each user.

## Write with the record's version

To correct an order's notes, send that field alone, with the tag from the read in `If-Match`.

```shell
curl -X PATCH https://shop.example.com/admin/api/orders/10263 \
  -H "Authorization: Bearer $SHOP_API_TOKEN" \
  -H 'If-Match: "WyIxMDI2MyIsM10"' \
  -H "Content-Type: application/json" \
  -d '{"notes": "Leave at the door"}'
```

The write checks `update`, validates with the form's rules, and runs the resource's hooks and [write events](../concepts/writes.md) in its transaction. The response carries the tag for the next edit.

- Without `If-Match`, the call gets a `428`. With a stale tag it gets a `412` that holds the current `record` and its `ETag`.
- `If-Match: *` writes over any version. A resource with `without_version_check` sends no tag and asks for none.
- A value that fails a rule, or a field that the write doesn't take, gets a `422` whose errors point at their fields, as in `/shipping_country`.

With `create`, a `POST` to the list returns a `201` with the record's URL in `Location`, and the record itself when the user may read it. A form that requires an upload, or a field that `without_fields` keeps out, refuses the create with a `422`. With `delete`, a `DELETE` takes the same preconditions, goes through the resource's **Delete** and returns a `204`. A soft-deleting resource moves the record to the trash.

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

A [versioned action](../resources/stale-saves.md#cover-other-edit-paths) needs `If-Match`, with one tag for each key in bulk. `requires_confirmation` asks the panel's users alone, since the call is the confirmation. An action with `requires_password_confirmation` answers `423`, and one that answers with a file `406`, before either runs.

## Follow a queued run

A [queued action](../actions/queued-actions.md) gets a `202` with its run's URL in `Location`. `GET /admin/api/runs/{id}` returns the run's action, progress and status: `queued`, `finished` or `cancelled`. An ended run lists each record's outcome in `records`.

The run answers its own user, in the panel and tenant where it started, for a day. Anyone else gets a `404`.

## Link related records

`relation_manager` opens what the [relation manager](../resources/relation-managers.md) itself offers: attach or associate, and detach or dissociate. Shop's items manager has none of them, so it answers a `403` until you add one.

`POST /admin/api/orders/10263/relationships/items` then links the records in `keys`. It checks the order's `update` and each related record's policy, and returns a `204`. A record that the manager can't link gets a `422` at `/keys`. An attach with a [`join_row_form`](../resources/relation-managers.md#show-the-join-rows-columns) takes the join row's values in `input`, with errors at pointers such as `/input/lead_time_days`. `DELETE` with `keys` unlinks the records and returns each one's outcome.

## Shape what scripts read and write

A marketplace's feed needs a shape that outlives changes to the table and the View page. Put this `api` method in `ProductResource`'s implementation, with `ProductFeedItem` and `PriceUpdate` from your `crate::api` module.

::include[../../../rust/examples/shop/samples/roadmap/integrations/http-api.rs#integrations/http-api/6]{meta='title="src/admin/resources/products.rs"'}

`representation::<T>()` needs `Serialize`, `JsonSchema` and `From<&Product>`, and the OpenAPI document describes a record by `T`'s schema. A list leaves out a record that the user may list but not view. A representation also loses a field that any part of the panel hides from the user.

`input::<I>()` needs `Input` and `Into<FormData<Product>>`. `PriceUpdate` maps the price alone, and the form's rules validate what it maps. Neither type widens what the user's policies and the access allow.

## Serve a resource without pages

The marketing platform issues Shop's coupons through the API, and nobody edits one in the panel. A resource that declares neither `fn form` nor `fn table` has no pages: its URLs in the panel answer `404`, and the sidebar, the global search and the create menu leave it out. Its records read as the type that `representation = ..` names, in the API, the MCP server and the application's own code, and a write takes the whole of its `input = ..`.

::include[../../../rust/examples/shop/samples/roadmap/integrations/http-api.rs#integrations/http-api/10]{meta='title="src/admin/resources/coupons.rs"'}

`IssuedCoupon` is a [fill struct](https://laravel.com/rust/docs/0.x/models#fill-structs) that derives `Validate` and `Fill` beside `Input`. A write checks the body with the struct's rules and the resource's [`rules`](../resources/authorization.md), as Laravel checks the input of a request, then decodes it, runs the policy and the hooks, and fills the record. The create and save hooks take it as their input. An update takes the whole input, since a fill struct writes each of its fields, and the OpenAPI document requires its members on a `PATCH` too. A write's event carries the changes of the representation's fields, which hold nothing that a client may not read.

Without `input`, the resource writes nothing, and the boot check refuses an access that opens a create or an update. The attribute refuses a resource with one of `fn form` and `fn table`, and a hook that builds or words a page:

```text
a resource without pages has nothing for `infolist` to build or word: remove it
```

## Serve a panel without pages

A service of its own returns a panel from `integrations`. `path("integrations")` serves it at `/integrations/api`, over the orders and the products with the accesses that they declare.

::include[../../../rust/examples/shop/samples/roadmap/integrations/http-api.rs#integrations/http-api/7]{meta='title="src/admin/mod.rs"'}

`Panel::without_ui` leaves out the login, the assets, the root view and the Inertia routes. Policies and scopes stay. Such a panel serves the API, an MCP server or both. Its boot check refuses a renderer, a page, a widget, a navigation, user menu items, the account pages that only a browser opens, and `Api::search`, whose results lead to pages:

```text
it has no UI, so no renderer draws it: drop `.renderer::<R>()`, or drop `without_ui()`
```

## Run an action on no record

`Api::action::<A>()` opens an action of the panel at `POST /admin/api/actions/{action}`, under that action's own authorization:

- A page's header action, which also asks the page's `authorize`.
- A [`PanelAction`](../actions/reference.md#the-traits), which runs for the user on no record and no page. Add it with `Panel::action::<A>()`, the one kind of action that a panel without pages can have.

The boot check refuses an action that the API opens unless exactly one page, or the panel, has it. It also refuses one that the panel adds and neither the API nor the MCP server opens.

## Tenants and nested resources

A [panel with tenants](../tenancy/index.md) serves the API under each tenant, at `/admin/{tenant}/api`, or at `/admin/api` on the tenant's own host. It checks the user's membership, and another tenant's record gets a `404`. A token that its user [limited to some tenants](access.md#limit-a-token-to-some-tenants) gets a `404` from the others.

A [nested resource](../resources/nested-resources.md) answers at `/admin/api/{parent}/{parent_key}/{resource}`, after its parent's scope and `view`. A child of another parent gets a `404`.

## Limits and origin

A user makes 120 calls a minute across their tokens, of which 30 may write or run an action. `Api::rate_limit` and `Api::write_rate_limit` change each, and a call past either gets a `429` with `Retry-After`.

A script's writes dispatch the panel's [write events](../reference/events.md#write-events) with `Origin::Api`, which holds the name of the personal access token or of the OAuth client, and the credential's ID. A policy's refusal dispatches `AuthorizationDenied` with the same origin. The [activity log](../resources/activity-log.md#understand-recorded-events) shows such a write as “Olivia Martin via the API”.

## Export the API description

`GET /admin/api/openapi.json` returns the [OpenAPI 3.1 document](../../shared/http-api.md#openapi) of every open operation. `halogen:openapi` writes the same document from the booted application, for a client generator or CI:

```shell
laravel halogen:openapi --panel admin --output openapi.json
```

It prints the document without `--output`, and needs `--panel` when several panels serve an API.

The document gives a list's rows and a record the Rust types of the columns that they show. Where the model's `serde` attributes write a column in another form, give the resource a [representation](#shape-what-scripts-read-and-write), whose schema is its own.

## Test the API

`api(&staff)` is a client whose first request creates a personal access token for the staff member, with `Scope::Read` unless `scopes` grants others. This one reads order 10263 through `OrderResource`.

::include[../../../rust/examples/shop/samples/roadmap/integrations/http-api.rs#integrations/http-api/9]{meta='title="tests/api.rs"'}

With the test kit's `contract-checks` feature, the client also checks each page of records, action result, run and problem against the wire contract. [Test the HTTP API](../testing/http-api.md) covers refused input, stale tags and queued actions.

## See also

- Reference: [HTTP API requests and responses](../../shared/http-api.md)
- How-to: [Give clients access](access.md)
- Testing: [Test the HTTP API](../testing/http-api.md)
- Explanation: [One panel, three interfaces](../concepts/three-doors.md)
- How-to: [Serve an MCP server](mcp-server.md)
