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

Let a warehouse script list pending orders, ship a selection and correct a delivery note. The script sends a staff member's [personal access token](access.md). Each operation needs both resource exposure and the user's policy approval. See [HTTP API requests and responses](../../shared/http-api.md) for the wire format.

## Enable the API

Register the token store and pass `Api::new()` to `Panel::api`. This `panel` function keeps the React pages and adds the API for a panel with orders and customers.

::include[../../../rust/examples/shop/samples/roadmap/integrations/http-api.rs#integrations/http-api/1]{meta='title="src/admin/mod.rs"'}

The API lives at `{panel}/api` or `{panel}/{tenant}/api`. Shop's orders use `/admin/api/orders` for the list and `/admin/api/orders/{key}` for a record. Unknown paths return a 404 problem.

API middleware limits each address to 600 calls per minute and bodies to 4 MB. Requests use bearer authentication outside the panel's session, CSRF and Inertia middleware. An OAuth token for the [MCP server](mcp-server.md) is bound to that server's URL. The API accepts personal access tokens only. Without their store the panel fails to boot.

```text
its API takes personal access tokens, which the panel keeps none of: add `.access_tokens::<S>()`, with the model that `halogen:install --ai` writes
```

An invalid or missing credential returns 401. The `WWW-Authenticate` challenge points to `/.well-known/oauth-protected-resource/admin/api` for resource metadata and scopes.

## Open a resource's operations

Resources start closed to the HTTP API. Put `fn api() -> ApiAccess<Self>` inside the resource's `#[halogen::resource]` implementation beside `form` and `table`. For orders, import both shipping actions and `ItemsRelationManager`.

::include[../../../rust/examples/shop/samples/roadmap/integrations/http-api.rs#integrations/http-api/3]{meta='title="src/admin/resources/orders.rs"'}

The warehouse can read orders, submit updates and run the shipping actions. `Order::user_id` stays private. `update` opens the resource's writable fields. To accept only a particular input, [define a separate type](#shape-what-scripts-read-and-write).

| Setter | Effect |
|---|---|
| `ApiAccess::none()` | Close every operation. |
| `ApiAccess::read()` | Allow list and record reads. |
| `create()`, `update()`, `delete()` | Enable `POST`, `PATCH` and `DELETE` independently. |
| `action::<A>()`, `bulk_action::<A>()` | Expose the named action under `/actions/{action}`. |
| `relation_manager::<M>()` | Expose the manager's link and unlink operations. |
| `without_fields([..])` | Exclude columns from results, search, filters, sorts and summaries for every user. |
| `description(..)` | Describe the resource in OpenAPI. |

Keep API exposure separate from `McpAccess`. At boot Halogen checks that the resource declares each exposed action and relation manager. The API reserves the slugs `actions`, `runs` and `search`.

A closed operation returns 404. An unsupported method returns 405 with `Allow`. Tokens need `read` for reads, `write` for creates, updates and relationships, `delete` for deletes and `actions` for action runs. A missing scope returns 403 with `insufficient_scope`. The user's policy still decides access to each record.

## Read lists and records

Request `GET /admin/api/orders?read=pending` to use Shop's pending tab. The list accepts `search`, `sort=-total`, `filter[name]`, `group` and `summaries=true`. Use `page` or `cursor` and a supported `per_page` of at most 50. An unavailable filter, sort, group or tab returns 422 naming the parameter.

The paginator's `data` contains the table projection. Grouped results add `groups`. Requesting summaries adds `summaries`.

`GET /admin/api/orders/10263` returns the View projection minus excluded fields. Keep the strong `ETag` intact, including quotes. A matching `If-None-Match` returns 304 with no body. An out-of-scope key returns 404. A denied `view` returns 403.

## Write with the record's version

To correct the notes, send only that field and put the tag from the read in `If-Match`.

```shell
curl -X PATCH https://shop.example.com/admin/api/orders/10263 \
  -H "Authorization: Bearer $SHOP_API_TOKEN" \
  -H 'If-Match: "WyIxMDI2MyIsM10"' \
  -H "Content-Type: application/json" \
  -d '{"notes": "Leave at the door"}'
```

The resource checks `update` and runs its validation, hooks and transaction. The [write events](../concepts/writes.md) identify the API as the origin. Save the returned tag for the next edit.

- A missing precondition returns 428. A stale tag returns 412 with the current `record` and `ETag`. Review them before retrying.
- `If-Match: *` accepts any version of an existing record. A resource using `without_version_check` omits the tag and requires no precondition.
- Invalid or excluded input returns 422 with JSON Pointers such as `/shipping_country`.

If you enable creation, `POST` to the collection returns 201 with `Location` and, when readable, the record and its tag. An enabled `DELETE` uses the update preconditions and returns 204. `DeleteAction` moves a soft-deleted record to the trash.

## Run actions

Send `selection` and `input` to `POST /admin/api/orders/actions/{action}`. This request ships all processing orders except order 10270.

```shell
curl -X POST https://shop.example.com/admin/api/orders/actions/mark-selected-as-shipped \
  -H "Authorization: Bearer $SHOP_API_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"selection": {"all": true, "read": "processing", "except": ["10270"]}, "input": {}}'
```

For a bulk action, send `keys` or use `all` with the list's `filters`, `search`, `read` and exclusions in `except`. The table's `max_selectable_records` applies. A record action takes one key. A resource action takes none.

Halogen authorizes each record, validates the input and applies the action's rate limit. The response includes action data and an outcome per record, `succeeded`, `rejected`, `failed` or `notAttempted`, with reasons where applicable. Errors point under `/input` or `/selection`.

A [versioned action](../resources/stale-saves.md#cover-other-edit-paths) requires `If-Match`. A versioned bulk action needs explicit keys and one tag per record. The request itself confirms the action. `requires_confirmation` prompts panel users only. A file response returns 406.

## Follow a queued run

A [queued action](../actions/queued-actions.md) returns 202 with the run URL in `Location`. Poll `{panel}/api/runs/{id}` for the ID, action, progress and status. Status is `queued`, `finished` or `cancelled`. Completed runs include `records` with individual outcomes.

Only the initiating user in the same panel and tenant can read the run. Other callers get 404. The run also returns 404 after a day.

## Link related records

`relation_manager` exposes the operations the [relation manager](../resources/relation-managers.md) provides. Shop's items manager needs an associate or dissociate action before a script can use that operation. A missing action returns 403.

With linking enabled, send `keys` to `POST /admin/api/orders/10263/relationships/items`. The manager checks the order's `update` ability and the related policy. A successful attach or associate returns 204. For an attach form, include join row values in `input`. `DELETE` with `keys` detaches or dissociates and reports each outcome.

## Shape what scripts read and write

For a marketplace feed, keep the response stable when the table or View page changes. Import `ProductFeedItem` and `PriceUpdate` from your `crate::api` module. Put this `api` method in the annotated `ProductResource` implementation.

::include[../../../rust/examples/shop/samples/roadmap/integrations/http-api.rs#integrations/http-api/6]{meta='title="src/admin/resources/products.rs"'}

`representation::<T>()` requires `Serialize`, `JsonSchema` and `From<&Product>`. The schema describes the feed in OpenAPI. Building a representation may load one record per list row, up to 50 per page.

`input::<I>()` requires `Input` and `Into<FormData<Product>>`. Map only prices in `PriceUpdate`. The resource still validates the resulting form state. Respect record scopes and field access when defining both types.

## Serve a panel without pages

For a separate service, return a `Panel<User>` from `integrations`. `path("integrations")` puts the API under `/integrations/api`. Register orders and products with their own exposure methods.

::include[../../../rust/examples/shop/samples/roadmap/integrations/http-api.rs#integrations/http-api/7]{meta='title="src/admin/mod.rs"'}

`Panel::without_ui` omits login, assets, the root view and Inertia routes. Keep resource policies and scopes. Use explicit input and representation types for the script's data.

The panel needs the API, MCP or both. A renderer, page, widget or navigation item fails its boot check.

## Tenants and nested resources

A [tenant panel](../tenancy/index.md) checks membership at `/admin/{tenant}/api`. Records outside that tenant return 404.

Request a [nested resource](../resources/nested-resources.md) under `{panel}/api/{parent}/{parent_key}/{resource}`. Halogen applies the parent's scope and `view` check first. A child under a different parent returns 404.

## Limits and origin

The default limit is 120 calls per minute per token and per user across tokens. Writes and actions have a second limit of 30 per minute. Configure `Api::rate_limit` and `Api::write_rate_limit` independently. Exceeding either returns 429 with `Retry-After`.

A policy refusal dispatches `AuthorizationDenied` with origin `Api`. Write events name the token as the client.

`Api::search` enables `GET /admin/api/search?search=` across readable resources. `Api::action::<A>()` exposes a page header action at `POST /admin/api/actions/{action}`.

## Export the API description

Request `GET {panel}/api/openapi.json` for the [OpenAPI 3.1 document](../../shared/http-api.md#openapi). It describes exposed operations, parameters, record and input schemas, bearer authentication and problem responses. Export the same document from the booted application for a client generator or CI.

```shell
laravel halogen:openapi
```

## Test the API

In a test with a staff user, `api(&staff)` creates a credential. Limit it to `Scope::Read` and request order 10263 through `OrderResource`.

::include[../../../rust/examples/shop/samples/roadmap/integrations/http-api.rs#integrations/http-api/9]{meta='title="tests/api.rs"'}

`assert_ok` checks the read. [Test the HTTP API](../testing/http-api.md) covers rejected input, stale tags and queued actions.

## See also

- Reference: [HTTP API requests and responses](../../shared/http-api.md)
- How-to: [Give clients access](access.md)
- Testing: [Test the HTTP API](../testing/http-api.md)
- Explanation: [One panel, three interfaces](../concepts/three-doors.md)
- How-to: [Serve an MCP server](mcp-server.md)
