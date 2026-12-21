---
title: HTTP API requests and responses
description: Look up HTTP routes, token scopes, list queries, version checks, actions, queued runs, problem details, limits and OpenAPI schemas.
type: reference
related:
  - integrations/http-api
  - shared/query
  - integrations/access
  - testing/http-api
  - shared/ai-tools
prerequisites:
  - concepts/three-doors
---

A script calls the [panel's HTTP API](../rust/integrations/http-api.md) as the token's user and receives JSON. Each resource opens its operations separately. The token can narrow the user's access. The panel still checks admission, applies resource scopes and policies, and validates writes as it does in the browser.

## Endpoints

| Method           | Path under `{panel}/api`                     | Operation                            |
| ---------------- | -------------------------------------------- | ------------------------------------ |
| `GET`            | `/{resource}`                                | List records                         |
| `GET`            | `/{resource}/{key}`                          | Read one record                      |
| `POST`           | `/{resource}`                                | Create a record                      |
| `PATCH`          | `/{resource}/{key}`                          | Update a record                      |
| `DELETE`         | `/{resource}/{key}`                          | Delete a record                      |
| `POST`           | `/{resource}/actions/{action}`               | Run a resource action or bulk action |
| `POST`, `DELETE` | `/{resource}/{key}/relationships/{relation}` | Link or unlink records               |
| `GET`            | `/runs/{id}`                                 | Follow a queued run                  |
| `GET`            | `/search?search={text}`                      | Search across readable resources     |
| `POST`           | `/actions/{action}`                          | Run a page or panel action           |
| `GET`            | `/openapi.json`                              | Read the OpenAPI document            |

Every `GET` route also answers `HEAD`. The panel chooses whether to serve global search and which page and panel actions to open. The API reserves `actions`, `runs` and `search` as path segments. An exposed resource can't use any of them as its slug.

Resource slugs, action names and relation names follow the [kebab-case naming rule](schema.md#identifiers). Use the record's route key for `{key}`. It can be a slug or an order number even when the primary key is an ID.

A tenant panel serves `/admin/{tenant}/api` or `/admin/api` on the tenant's host. A missing membership and a [token restricted to other tenants](../rust/integrations/access.md#limit-a-token-to-some-tenants) both give `404`. This keeps the caller from learning which tenants exist.

A nested resource has only the path `/{parent}/{parent_key}/{resource}`. The API applies the parent's scope and checks `view` on the parent first. A child under the wrong parent returns `404`.

After authentication, an unknown path or a closed operation returns `404`. A method the path never accepts returns `405` with `Allow`. For example, `PUT /orders` returns `Allow: GET, HEAD, POST`.

## Authentication

Send a [personal access token](../rust/integrations/access.md) or an [OAuth access token](../rust/integrations/oauth.md) as a bearer credential, including on requests for OpenAPI.

```shell
curl -i 'https://shop.example.com/admin/api/orders?per_page=25' \
  -H "Authorization: Bearer $SHOP_API_TOKEN" \
  -H 'Accept: application/json'
```

A missing token returns `401` even on an unknown path or a request that accepts HTML. The challenge points to the protected resource metadata (RFC 9728).

```http
WWW-Authenticate: Bearer resource_metadata="https://shop.example.com/.well-known/oauth-protected-resource/admin/api", scope="read"
```

An unknown, expired or revoked token, or one issued for another server, gets `401` with `error="invalid_token"` in the challenge.

Fetch `resource_metadata` up to 60 times per minute per network, an IPv4 address or an IPv6 `/64`. The response carries `Cache-Control: public, max-age=3600`. Its `resource` is the API root URL for the panel or tenant the script called. When the panel serves OAuth, `authorization_servers` lists the panel's URL.

Request an OAuth token with that exact API URL as `resource` (RFC 8707). A token for the MCP server or another tenant's API fails the audience check with `invalid_token`.

| Scope     | Operations                      |
| --------- | ------------------------------- |
| `read`    | List, read and search           |
| `write`   | Create, update, link and unlink |
| `delete`  | Delete records                  |
| `actions` | Run actions                     |

A scope such as `read:orders` covers one resource. `POST /actions/{action}` requires `actions` across all resources. A missing scope returns `403`. The `WWW-Authenticate` challenge includes `error="insufficient_scope"`, the required `scope` and `resource_metadata`. A policy denial also returns `403` and can give the policy's message in `detail`.

## Lists

| Parameter        | Value                                                                                                |
| ---------------- | ---------------------------------------------------------------------------------------------------- |
| `search`         | Text to find in the list                                                                             |
| `sort`           | Up to five comma-separated sortable columns. Prefix a descending sort with `-`, as in `-total`.      |
| `filter[name]`   | One value, `filter[name][]` for several, or `filter[name][key]` for a filter's fields                |
| `page`, `cursor` | A page number starting at 1 or a cursor for a cursor-paginated list                                  |
| `per_page`       | The largest offered size that fits the request, or the smallest if none fits. The cap is 50 records. |
| `group`          | A group name, with `-` for descending order                                                          |
| `read`           | A tab or lens name, such as `processing`                                                             |
| `summaries`      | `true` or `1` to request column summaries                                                            |

A script starts without the browser's default tab, group or filters. A lens supplies its own columns, filters, sorts and groups. See [Query strings](query.md) for bracket syntax and limits.

An unavailable filter, sort, group, tab or lens returns `422`. So does a search on a list with no search. Each error names the parameter in `detail`, for example ``"`filter[status]`: `status` isn't a filter of these records."``. It omits `pointer` because the parameter belongs to the URL.

No search, filter, sort, group or summary can use a field the API excludes. Excluding a foreign key such as `customer_id` also removes its relationship, including `customer__name`, from rows and queries. Global search skips the entire resource if it excludes any fields, since even a match could disclose a value.

The response uses Laravel's [paginator](records.md#paginators) and carries `Cache-Control: private, no-cache`. This example shows a numbered page for a shop with one order.

```json
{
  "current_page": 1,
  "data": [{ "number": "10263", "status": "processing", "total": "128.50" }],
  "first_page_url": "https://shop.example.com/admin/api/orders?per_page=25&page=1",
  "from": 1,
  "last_page": 1,
  "last_page_url": "https://shop.example.com/admin/api/orders?per_page=25&page=1",
  "links": [
    { "url": null, "label": "&laquo; Previous", "page": null, "active": false },
    {
      "url": "https://shop.example.com/admin/api/orders?per_page=25&page=1",
      "label": "1",
      "page": 1,
      "active": true
    },
    { "url": null, "label": "Next &raquo;", "page": null, "active": false }
  ],
  "next_page_url": null,
  "path": "https://shop.example.com/admin/api/orders",
  "per_page": 25,
  "prev_page_url": null,
  "to": 1,
  "total": 1
}
```

Every page includes `data`, `per_page`, `next_page_url` and `prev_page_url`. An unavailable URL is `null`. Follow the URLs to keep the query, including the search, filters, sort and group. Each link supplies its own `page` or `cursor`.

- Numbered pages include `current_page`, `from` and `to`. The last two are `null` on an empty page. Without a count, the page omits `total`, `last_page`, `last_page_url` and `links`.
- Cursor pages replace the numbers with `next_cursor` and `prev_cursor`. An unavailable cursor is `null`.
- A grouped page adds `groups`. Each group has `key`, `title`, `start` and `count`, plus `summaries` for summarized columns. Records without a group value have a `null` key and title.
- A request for summaries adds `summaries` when the list summarizes columns. `all` covers all matches when available. `page` covers the current page and is absent when one page holds all matches. A summary of no values is `null`.

Each row in `data` uses the list or lens columns by name. Hidden columns are absent. A resource can supply its own representation instead. Such a list skips records the user may list but can't view.

## Records

`GET /{resource}/{key}` returns a JSON object with the **View** fields by column name or the resource's own representation. The policy checks `view`, falling back to `update` only if the policy defines no `view`. A resource without a **View** page follows the same rule.

Hidden and excluded fields are absent, including the relationship of an excluded foreign key. A visible field can hold `null`. The API sends the record's version in `ETag` and omits it from the body. The response carries `Cache-Control: private, no-cache`, so revalidate a cached copy before reuse.

Send creates and updates as JSON objects with `Content-Type: application/json`. For a form, name only the fields to change on a `PATCH`. A resource's own input is decoded as a whole. Supply its required members on `PATCH` too. A field the form write refuses, including an excluded field, returns `422` at its pointer, such as `/fee`.

| Request                    | Success                                                                                                                                 |
| -------------------------- | --------------------------------------------------------------------------------------------------------------------------------------- |
| `POST /{resource}`         | `201` with the record URL in `Location`, the record and its `ETag` when versioned. The body is empty if the user can't read the result. |
| `PATCH /{resource}/{key}`  | `200` with the saved record and its `ETag` when versioned, or `204` if the save puts the record outside the user's reach                |
| `DELETE /{resource}/{key}` | `204` with no body                                                                                                                      |

## Preconditions

A strong `ETag` identifies both the route key and the version. Treat it as opaque and keep its quotes. On a read, send it in `If-None-Match`. A match returns `304` with no body. This comparison accepts weak tags too.

Send `If-Match` on `PATCH`, `DELETE` and actions that require a version. A resource that disables version checks sends no tag and requires none. A weak tag such as `W/"tag1"` never matches in `If-Match`.

| `If-Match`         | Result                                                                                                                                                                                  |
| ------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Missing            | `428 Precondition Required`. Nothing changes.                                                                                                                                           |
| Stale tag          | `412 Precondition Failed`. A single-record conflict returns the current `record` and its `ETag` without writing.                                                                        |
| Current strong tag | The write checks authorization, validates input and runs its hooks. For a patch or delete, the server checks the version again on the locked record. An intervening save returns `412`. |
| `*`                | Accept the version the server finds, even if it differs from the one the script read.                                                                                                   |

One header can carry several tags, as in `If-Match: "tag1", "tag2"`. For a versioned bulk action, select explicit keys and send one strong tag per key, or use `*`. A missing tag for a key returns `428`. The server checks every version before any record runs.

A stale version at that check returns `412` without a single `record` or `ETag`. Read the selection again before retrying. If a record changes between that check and its lock, the run skips that record.

## Actions

Send `selection` and the action's `input` to `POST /{resource}/actions/{action}`. This selection holds back order 10310 from a batch of processing orders.

```json
{
  "selection": { "all": true, "read": "processing", "except": ["10310"] },
  "input": {}
}
```

| Target                  | `selection`                                                                                                            |
| ----------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| One record              | Supply exactly one route key, as in `{ "keys": ["10263"] }`.                                                           |
| Explicit bulk selection | Supply `keys` alone, as an array of route keys.                                                                        |
| All matches             | Set `all` to `true`. Optionally narrow the list with `filters`, `search` and `read`, then remove the keys in `except`. |
| Whole resource          | Omit `selection`.                                                                                                      |

A bulk selection that combines keys with `all: true` or its narrowing options returns `422` at `/selection`. The same pointer covers `all` on a versioned bulk action and selections over the limit. The table sets the limit for synchronous actions. Queued selections allow up to 100,000 records.

A missing key, several keys or `all: true` on a single-record action returns `422` at `/selection/keys`. Invalid selection values have pointers such as `/selection/read` or `/selection/filters/status`. Send `input` as an object. Omit it for an action with no fields. A field error points under `/input`.

A synchronous resource action returns `records` and `data`. Check every outcome even on `200`. In this example, the policy rejects one of two orders selected by key.

```json
{
  "records": [
    { "key": "10263", "outcome": "succeeded" },
    { "key": "10264", "outcome": "rejected", "reason": "Only a pending or processing order ships." }
  ],
  "data": null
}
```

| `outcome`      | Meaning                                                                              |
| -------------- | ------------------------------------------------------------------------------------ |
| `succeeded`    | The action ran and kept its writes.                                                  |
| `rejected`     | The record was out of reach, failed a check, changed after selection or was skipped. |
| `failed`       | The action failed and rolled back this record's writes.                              |
| `notAttempted` | The run stopped before this record or rolled it back with the rest of an atomic run. |

Each `key` is the selected route key. The run can omit `title` and `reason`. Resources that exclude fields omit titles. A resource-wide action returns an empty `records` array. An action with no return data sends `data: null`.

`POST /actions/{action}` takes only `input` and returns only `data` on synchronous success. The request itself confirms the action. A file download requires the browser and returns `406`. A recent password confirmation requires the user's password, which a token can't supply, so the API returns `423`.

## Queued runs

The panel serves `/runs/{id}` when a resource opens an action. After a queued resource action passes its checks, a `202` gives the run URL in both `Location` and `run`. For example, a magazine queues delivery of an issue.

```http
HTTP/1.1 202 Accepted
Location: https://magazine.example.com/admin/forge/api/runs/0198c3a0-7d6e-7c41-9a55-2f1f6f2f7a10
Cache-Control: no-store
Content-Type: application/json

{"run":"https://magazine.example.com/admin/forge/api/runs/0198c3a0-7d6e-7c41-9a55-2f1f6f2f7a10"}
```

Send `GET` to that URL as the user who started the run, in the same panel and tenant. The URL works for one day from the start. Another user, panel or tenant gets `404`, as does an expired run.

```json
{
  "id": "0198c3a0-7d6e-7c41-9a55-2f1f6f2f7a10",
  "action": "send-issue",
  "status": "finished",
  "progress": 100,
  "records": [{ "key": "6", "outcome": "succeeded" }]
}
```

`status` is `queued`, `finished` or `cancelled`. `progress` runs from 0 to 100. The response omits `records` until the run produces its final outcomes. A cancelled run can report its status before those outcomes arrive.

## Relationships

Both methods at `/{resource}/{key}/relationships/{relation}` require `write`. Send a nonempty `keys` array. The API binds the relation manager as the owner's **Edit** page does and checks the related records' policies.

- `POST` attaches or associates records and returns `204`. Send join row values in `input` when the attach form requests them.
- `DELETE` detaches or dissociates records. It returns each outcome in `records` and `null` in `data`.

Empty keys or a record the manager can't link give `422` at `/keys`. Attach form errors point under `/input`. A closed manager returns `404`. A manager that doesn't offer the operation to this user returns `403`.

## Errors

The API sends [RFC 9457 problems](https://github.com/halogenhq/halogen/blob/main/contract/v1/errors.schema.json) as `application/problem+json`. The omitted `type` means `about:blank`. The `title` is the reason phrase for the HTTP `status`.

```json
{
  "title": "Unprocessable Entity",
  "status": 422,
  "detail": "The shipping country field is required.",
  "errors": [
    { "detail": "The shipping country field is required.", "pointer": "/shipping_country" }
  ]
}
```

Laravel supplies the public message in `detail` and leaves out context added for the log. The API omits `detail` when it would repeat `title`. For a server failure, internal messages appear only with `APP_DEBUG` enabled. An explicit message for the caller can appear even with debugging off.

A `422` for invalid body fields lists the first message per field in `errors`. Each `pointer` is a JSON Pointer (RFC 6901) into the body, such as `/input/note`. A request-wide error or query parameter error has no pointer. A body that doesn't match the declared input can produce a request-wide `422` or a `400` during decoding. Other statuses omit `errors`. Only a single-record `412` includes `record`.

| Status | Cause                                                                                                                    |
| ------ | ------------------------------------------------------------------------------------------------------------------------ |
| `400`  | The server couldn't decode the request. Check the JSON and the declared input shape.                                     |
| `401`  | Missing, invalid, expired, revoked or misdirected token                                                                  |
| `403`  | Missing scope, refused panel access, policy denial, a read-only table or an unavailable manager operation                |
| `404`  | Unknown path, closed resource, operation, action or manager, unreachable tenant, parent or record, or an unavailable run |
| `405`  | Method outside the path's `Allow` list                                                                                   |
| `406`  | Action that downloads a file                                                                                             |
| `412`  | Stale or mismatched version                                                                                              |
| `413`  | Body over 4 MiB                                                                                                          |
| `422`  | Invalid input, excluded form field, unsupported query, invalid selection or invalid relationship keys                    |
| `423`  | Action requiring password confirmation                                                                                   |
| `428`  | Missing version precondition                                                                                             |
| `429`  | Rate limit exceeded                                                                                                      |

Browser pages report validation failures as [Inertia errors](flash-and-errors.md#validation-errors).

## Limits

| Limit                                         | Default                |
| --------------------------------------------- | ---------------------- |
| Calls per user across tokens                  | 120 per minute         |
| Writes and action calls within that allowance | 30 per minute          |
| Calls per network before authentication       | 600 per minute         |
| Metadata requests per network                 | 60 per minute          |
| Global searches per user                      | 60 per minute          |
| Records per page                              | 50                     |
| Request body                                  | 4 MiB                  |
| Run lookup                                    | One day from the start |

The panel can change the first two limits. After a `429`, wait the number of seconds in `Retry-After`.

## OpenAPI

`GET {panel}/api/openapi.json` returns the same OpenAPI 3.1 document with JSON Schema 2020-12 for every admitted token. The built-in descriptions use English, the fallback locale, regardless of the user's language. The paths describe what the panel opens. Each call still needs permission.

| Part                                  | Contents                                                                                                     |
| ------------------------------------- | ------------------------------------------------------------------------------------------------------------ |
| Paths                                 | Open operations and parameters, tagged by resource slug                                                      |
| `{resource}.row`, `{resource}.record` | The types of the list columns and **View** fields. A custom representation supplies its own schema for both. |
| Request bodies                        | Form fields or the resource's own input. Only a form-based `PATCH` drops all required fields.                |
| Responses                             | Shared components for pages, action results, queued runs and problems                                        |
| Security                              | HTTP bearer authentication                                                                                   |

The default row and record schemas require no property because policies can hide any field. A related column can be `null` when the relationship is empty. A computed or formatted value can have any JSON type. The schema leaves the fields of an action's `input` object open because they depend on the user.

The largest safe integer in JavaScript is `2^53 - 1`. Columns that can exceed it allow integers or strings. A larger key travels as text. Preserve that string to avoid losing precision.

For a tenant panel, set the server URL's `{tenant}` variable in the path or host. [Export the document](../rust/integrations/http-api.md#export-the-api-description) with `halogen:openapi` to generate a client or compare schemas in CI.

## See also

- [Test the HTTP API](../rust/testing/http-api.md) shows how to assert responses and denials.
- [Record data](records.md) describes keys, projections and pagination.
- [The API contract](https://github.com/halogenhq/halogen/blob/main/contract/v1/api.schema.json) defines the shared success bodies.
