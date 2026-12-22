---
title: HTTP API
description: Expose resources to scripts, use entity tags for writes, run actions and export the OpenAPI document.
type: reference
related:
  - integrations/access
  - integrations/oauth
  - integrations/resource-access
  - test-and-deploy/test-extensions
prerequisites:
  - integrations
api:
  rust: halogen::api::ApiAccess
  go: halogenhq.dev/halogen/api.Access
---

The HTTP API lets scripts read and change records through operations you open on each resource.

::include[../../rust/examples/shop/docs/integrations/src/http_api.rs#integrations/http-api/1]{meta='title="src/admin/panel.rs"'}

::include[../../go/examples/shop/docs/integrations/http-api/admin/panel.go#integrations/http-api/1]{meta='title="admin/panel.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Panel service | `Panel::api` | `Panel.API` | Mounts the API under the panel path. |
| Global search | `Api::search` | `API.Search` | Enables `GET /search?search={text}`. Off by default. |
| Limits | `rate_limit`, `write_rate_limit` | `RateLimit`, `WriteRateLimit` | Defaults to 120 requests per minute per user across tokens, including 30 writes or actions. |
| Panel or page action | `Api::action` | `API.Action` | Exposes an action outside a resource. |
| No browser pages | `without_ui` | `WithoutUI` | Serves only the API, MCP or both. |
| Resource access | `ResourceHooks::api`, `StoreHooks::api` | `Resource.API`, `StoreResource.API` | Sets access independently of AI. |
| Closed resource | `ApiAccess::none` | `api.NewAccess` | Opens nothing by default. |
| Reads | `ApiAccess::read` | `api.NewReadAccess` | Opens lists and records. |
| Writes | `create`, `update`, `delete` | `Create`, `Update`, `Delete` | Enables individual operations. |
| Actions | `action`, `bulk_action` | `Action`, `BulkAction` | Opens a registered resource, record or bulk action. |
| Relationships | `relation_manager` | `RelationManager` | Opens supported link and unlink operations. |
| Exclusions | `without_fields` | `WithoutFields` | Removes columns from reads, queries and writes. |
| Description | `description` | `Description` | Describes the resource for clients. |
| Output | `representation` | `Representation` | Defines the JSON returned for rows and records. |
| Input | `input` | `Input` | Maps a typed request into form data. |

## Enable the API

Register [personal tokens](access.md) or [OAuth](oauth.md). Send a bearer credential with every request. Resource paths below are relative to `/admin/api`. Use `/admin/{tenant}/api` for path tenancy or `/admin/api` on the tenant's host. Nested resources use `/{parent}/{parent_key}/{resource}`.

## Open a resource's operations

::include[../../rust/examples/shop/docs/integrations/src/http_api.rs#integrations/http-api/3]{meta='title="src/admin/orders.rs"'}

::include[../../go/examples/shop/docs/integrations/http-api/admin/orders.go#integrations/http-api/3]{meta='title="admin/orders.go"'}

Boot checks the actions and managers against the resource. Deletion requires :rust[`DeleteAction`]:go[`action.NewDeleteAction`]. Excluding a foreign key hides its relationship too. Global search skips resources with exclusions.

## Requests and responses [#requests-and-responses]

### Read lists and records

Select a tab or lens with `read` when needed. The browser's default tab, grouping and filters don't apply.

```sh
curl -H "Authorization: Bearer $SHOP_TOKEN" \
  'https://shop.example.com/admin/api/orders?read=pending&sort=-total'
```

Use `search`, `filter[name]`, `sort`, `group` and `summaries=true` to shape the list. Page with `page` or `cursor` and `per_page` (maximum 50). Prefix descending columns with `-`. Follow `next_page_url` for the next page.

`GET /orders/10263` reads the order by route key. Check the policy's :rust[`view`]:go[`View`] even with :rust[`without_view_page`]:go[`WithoutViewPage`]. Hidden fields are absent. A visible value can be `null`.

### Write with the record's version

| Request | Body | Success |
|---|---|---|
| `POST /orders` | JSON fields | `201` and `Location`, with the record under `read` |
| `PATCH /orders/10263` | Changed fields | `200` with the record or `204` if it left the caller's scope or the caller lacks `read` |
| `DELETE /orders/10263` | None | `204` |

Keep the quoted `ETag` from a read. Send it in `If-None-Match` to revalidate (`304` when unchanged). Send it in `If-Match` for patches, deletes and versioned actions. A missing tag returns `428`. For a single record, a stale tag returns `412` with the current tag, and the current record under `read`.

`If-Match: *` accepts any version. :rust[With `without_version_check`, the response omits the tag and writes require none.]:go[With `WithoutVersionCheck`, record responses still carry an `ETag`, but writes skip the `If-Match` check.]

### Actions

`POST /orders/actions/{action}` accepts `input` and `selection`. For one order use a single route key.

```json
{ "selection": { "keys": ["10263"] }, "input": {} }
```

Omit `selection` for the entire resource. For bulk actions supply keys or `all: true` with optional `filters`, `search`, `read` and `except`. Versioned bulk actions require explicit keys and one tag per key in `If-Match` or `*`. Synchronous selections respect :rust[`max_selectable_records`]:go[`MaxSelectableRecords`]. Queued runs allow 100,000 records.

The request satisfies :rust[`requires_confirmation`]:go[`RequiresConfirmation`]. Actions with :rust[`requires_password_confirmation`]:go[`RequiresPasswordConfirmation`] return `423` and downloads return `406`. Even on `200`, check `data` and each outcome in `records` for `succeeded`, `rejected`, `failed` or `notAttempted`.

For `202`, poll `Location` at `GET /runs/{id}`. Track `progress` and `status` (`queued`, `finished`, `cancelled`) until outcomes arrive.

### Run an action on no record

[Register the action](resource-access.md#open-an-action-outside-a-resource) and send only `input` to `POST /actions/{action}` with the panel-wide `actions` scope.

### Link related records

Send `keys` to `/{resource}/{key}/relationships/{relation}` under `write`. Use `POST` to attach or associate and `DELETE` to detach or dissociate. For attach, pass :rust[`join_row_form`]:go[`JoinRowForm`] values in `input`.

### Errors

Read `application/problem+json`. Bodies over 4 MiB return `413`. The API allows 600 requests per minute per network before authentication.

Check credentials on `401`, the tenant's [subscription](../users-and-access/tenant-pages.md) on `402`, scopes and policies on `403`, paths and record scope on `404`. Fix invalid JSON on `400`. For `422`, follow `errors` pointers such as `/input/note`. On `429`, wait `Retry-After` seconds.

## Shape what scripts read and write

A marketplace can read availability and change only the price. :rust[Enable the `derive` feature of `schemars` for the output schema.]

::include[../../rust/examples/shop/docs/integrations/src/http_api.rs#integrations/http-api/feed]{meta='title="src/admin/products.rs"'}

::include[../../go/examples/shop/docs/integrations/http-api/admin/feed.go#integrations/http-api/feed]{meta='title="admin/feed.go"'}

::include[../../rust/examples/shop/docs/integrations/src/http_api.rs#integrations/http-api/6]{meta='title="src/admin/products.rs"'}

::include[../../go/examples/shop/docs/integrations/http-api/admin/products.go#integrations/http-api/6]{meta='title="admin/products.go"'}

Supply all required input members even on `PATCH`. Keep private values out of the conversion. With a representation, lists skip records the caller cannot view. Use a representation when the model's JSON differs from its schema.

## Serve a resource without pages

Replace the form and table with a resource representation. For creates and updates, declare the complete input type on the resource.

::include[../../rust/examples/shop/docs/integrations/src/http_api.rs#integrations/http-api/10]{meta='title="src/admin/resources/coupons.rs"'}

::include[../../go/examples/shop/docs/integrations/http-api/admin/coupons.go#integrations/http-api/10]{meta='title="admin/coupons.go"'}

Send both coupon fields on every write. :rust[The input derives `Input`, `Validate` and `Fill`. Halogen checks the resource's `rules` alongside the input rules.]:go[Halogen checks the input's `Rules` and the resource's `RulesFunc` before filling the model.]

## Serve a panel without pages

Omit the renderer, pages, navigation, account features and global search. Keep the access rules for each resource.

::include[../../rust/examples/shop/docs/integrations/src/http_api.rs#integrations/http-api/7]{meta='title="src/admin/integrations.rs"'}

::include[../../go/examples/shop/docs/integrations/http-api/admin/integrations.go#integrations/http-api/7]{meta='title="admin/integrations.go"'}

## Export the API description

Fetch `GET /admin/api/openapi.json` or export OpenAPI 3.1 from the application. Specify the panel when several serve APIs. Omit `--output` for standard output.

```sh
laravel halogen:openapi --panel admin --output openapi.json
```

Verify the route key with a [read as staff](../test-and-deploy/test-extensions.md#http-api). :rust[Enable `contract-checks` to validate list, search, action and run responses.]

::include[../../rust/examples/shop/docs/integrations/tests/samples/http_api.rs#integrations/http-api/9]{meta='title="tests/api.rs"'}

::include[../../go/examples/shop/docs/integrations/http-api/tests/api_test.go#integrations/http-api/9]{meta='title="tests/api_test.go"'}
