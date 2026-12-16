---
title: "HTTP API requests and responses"
description: The panel API's routes, bearer authentication, list queries, ETag preconditions, action selections, queued runs, problem details and OpenAPI document.
type: reference
related:
  - integrations/http-api
  - shared/query
  - integrations/access
  - shared/mcp-tools
prerequisites:
  - concepts/three-doors
roadmap: [P59]
---

The HTTP API serves the operations that each resource opens to scripts as JSON, to a client that sends a user's personal access token. Every call runs the panel's own handlers under that user's policies and the resource's scope, so it reads and writes what the user could in the panel, and less where the resource or the token says so. The [edition guide](../rust/integrations/http-api.md) declares what opens.

## Endpoints

| Method | Path below `{panel}/api` | Operation |
|---|---|---|
| `GET` | `/{resource}` | List |
| `GET` | `/{resource}/{key}` | Read |
| `POST` | `/{resource}` | Create |
| `PATCH` | `/{resource}/{key}` | Update |
| `DELETE` | `/{resource}/{key}` | Delete |
| `POST` | `/{resource}/actions/{action}` | Run an action or a bulk action |
| `POST`, `DELETE` | `/{resource}/{key}/relationships/{relation}` | Link or unlink related records |
| `GET` | `/runs/{id}` | Read a queued run |
| `GET` | `/search?search=` | Search the readable resources |
| `POST` | `/actions/{action}` | Run a page's action |
| `GET` | `/openapi.json` | The OpenAPI document |

In a panel with tenants, `{panel}` is followed by the tenant's segment, `/admin/{tenant}/api`, or the API answers on the tenant's own host. A nested resource answers under its parent's records alone, `/{parent}/{parent_key}/{resource}`, after the parent's scope and `view`; a record under another parent is a `404`. Slugs, action names and relations follow the [naming rule](routes.md).

An operation that the resource doesn't open is a `404`, as is a path that no route takes. A method that a path never takes, such as `PUT /{resource}`, is a `405` with `Allow`.

## Authentication

Send a personal access token of one of the panel's users in `Authorization: Bearer`:

```shell
curl 'https://shop.example.com/admin/api/orders?per_page=25' \
  --header "Authorization: Bearer $SHOP_API_TOKEN" \
  --header 'Accept: application/json'
```

A request without a token, or with one that is unknown, expired or revoked, is a `401` whose challenge leads to the API's metadata (RFC 9728):

```text
WWW-Authenticate: Bearer resource_metadata="https://shop.example.com/.well-known/oauth-protected-resource/admin/api", scope="read"
```

An OAuth token of the panel's MCP server is bound to that server (RFC 8707) and gets the same `401`. A token's scopes narrow what the user may do: `read` for lists, reads and search, `write` for creates, updates and relationships, `delete` for deletes, and `actions` for actions. A call that needs a scope the token lacks is a `403` whose challenge names it, `Bearer error="insufficient_scope", scope="actions"`. A policy's denial is a `403` with the policy's message.

## Lists

| Parameter | Takes |
|---|---|
| `search` | The list's search |
| `sort` | Comma-separated sortable columns, each `-col` from the highest value down |
| `filter[name]` | A filter's value, `filter[name][]` for several, `filter[name][key]` for a filter's fields |
| `page`, `cursor` | The page of a numbered list, or the cursor of a cursor-paginated one |
| `per_page` | One of the list's page sizes, at most 50 |
| `group` | One of the list's groups, `-group` from the highest value down |
| `read` | One of the list's tabs, by name |
| `summaries` | `true` for the summaries of the columns that the list sums up |

[Query strings](query.md) defines the brackets and their limits. Each parameter must name what the list offers the user, so a filter, a sort, a group or a tab that it doesn't offer is a `422` whose errors name the parameter in their `detail`, with no `pointer`, since a JSON Pointer locates the body. A field that the resource keeps out of the API is never searched, filtered, sorted, grouped or summed, nor is a column of the relationship whose foreign key it is, as `customer__name` is of `customer_id`.

The answer is the framework's paginator as it serializes, its records in `data`, each as the list's table projects it or as the resource's representation for the API answers:

```json
{
  "data": [{ "number": "10263", "status": "processing", "total": "128.50" }],
  "current_page": 1,
  "last_page": 1,
  "per_page": 25,
  "total": 1
}
```

A grouped page holds `groups` beside `data`, each group's `key`, `title`, `start` and `count`, as the contract's `RecordGroup` describes it. With `summaries=true` it holds `summaries`, the sums, averages, counts and ranges of each summarized column over the page and over every matching record, as its `TableSummaries` does. The paginator's links to other pages, such as `next_page_url`, keep the request's query string with their own `page` or `cursor`, so a script that follows them reads the same search, filters, sort and group.

A representation answers for a record that the user may view, so a list leaves out a record that the user may list but not view, and holds no field of the representation that the resource keeps out or that the user's policies hide in the panel.

## Records

`GET /{resource}/{key}` answers the record as its View page projects it, or as the resource's representation answers, with no field that the resource keeps out or that the user's policies hide, and nothing of a relationship whose foreign key is kept out. `Cache-Control: private, no-cache` tells a client to ask again each time.

The policy alone decides whether the user reads a record: by its `view`, or by its `update` where it has no `view`. A resource without a View page answers its records too, so leaving the page out hides none of them.

The record's version is its `ETag`, a strong entity tag that names the record and its version. Keep it whole, quotes included, and never read anything into it. A read with `If-None-Match` that names the current tag is a `304` with no body. A resource that checks no version sends no `ETag`.

`POST /{resource}` creates a record from the body's fields and answers `201` with the record, its `ETag` and its URL in `Location`, or with no body when the user may not read what they created. `PATCH` saves the body's fields alone, so none of them is required, and answers the record with its new `ETag`. `DELETE` answers `204`.

## Preconditions

`PATCH`, `DELETE` and an action that requires the record's version take the record's `ETag` in `If-Match`:

| `If-Match` | Answer |
|---|---|
| Absent | `428 Precondition Required`; nothing is written |
| A tag of another version | `412 Precondition Failed`, with the record as it is now in `record` and its `ETag`; nothing is written |
| The record's tag | The write runs its authorization, validation and hooks, and checks the version again on the record that it locks, so a save that lands in between is a `412` too |
| `*` | The write runs whatever the version |

A bulk action that requires the versions takes one tag per selected record in one `If-Match`, `"tag1", "tag2"`, and names its records by their keys: a record without a tag is a `428`, and one whose tag names another version a `412` before any record runs. A weak tag, `W/"..."`, never matches.

## Actions

`POST /{resource}/actions/{action}` takes the records to run on and the action's input:

```json
{
  "selection": { "all": true, "read": "processing", "except": ["10270"] },
  "input": {}
}
```

| `selection` | Runs on |
|---|---|
| `{ "keys": ["10263"] }` | The records with these keys; one key at most for an action of one record |
| `{ "all": true, "filters", "search", "read", "except" }` | Every record that the list's filters, search and tab find, but those of `except`, up to the list's selection limit |
| Absent | No record, for an action of the resource as a whole |

The answer holds one outcome per selected record and the action's data:

```json
{
  "records": [
    { "key": "10263", "title": "10263", "outcome": "succeeded" },
    { "key": "10264", "title": "10264", "outcome": "rejected", "reason": "The order has shipped." }
  ],
  "data": null
}
```

An outcome is `succeeded`, `rejected` (out of the user's reach, or refused by the action), `failed` (its writes rolled back) or `notAttempted`. A run never asks for a confirmation: the call is the client's. An action that answers with a file is a `406`, and one that needs a recent password confirmation a `423`.

## Queued runs

A queued action answers `202 Accepted` once its run is checked:

```text
HTTP/1.1 202 Accepted
Location: https://shop.example.com/admin/api/runs/0198c3a0-7d6e-7c41-9a55-2f1f6f2f7a10
```

The body repeats the URL as `{ "run": "..." }`. `GET` at that URL reads the run:

```json
{ "id": "0198c3a0-7d6e-7c41-9a55-2f1f6f2f7a10", "action": "mark-selected-as-shipped", "status": "finished", "progress": 100,
  "records": [{ "key": "10263", "outcome": "succeeded" }] }
```

`status` is `queued`, `finished` or `cancelled`, `progress` runs from 0 to 100, and `records` holds each record's outcome once the run ends. The run belongs to the user who started it, in its panel and tenant: anyone else's `GET` is a `404`, and so is a run that started over a day ago.

## Relationships

`POST /{resource}/{key}/relationships/{relation}` links the records whose keys `keys` lists through the relation manager's attach or associate, with its attach form's join row values in `input`, and answers `204`. `DELETE` with `keys` unlinks them through the detach or dissociate that the manager declares, whether or not it also links records, and answers each record's outcome, as an action does. A record that the manager can't link is a `422` at `/keys`, and a manager that links or unlinks nothing a `403`.

## Errors

Every error is RFC 9457's `application/problem+json`, with the status's reason as its `title` and the error's public message, as Laravel words it, in `detail`:

```json
{
  "title": "Unprocessable Entity",
  "status": 422,
  "detail": "The shipping country field is required.",
  "errors": [{ "detail": "The shipping country field is required.", "pointer": "/shipping_country" }]
}
```

The public message is what the error's author wrote for the user, without the context that a developer added to it. A server's failure tells its message only under `APP_DEBUG`, or when it was raised for the user with a message of its own, so in production it has no `detail`. A detail that would only repeat the status's reason is left out.

A `422` holds one entry per failed input, its `pointer` a JSON Pointer (RFC 6901) into the body: `/shipping_country`, an action's `/input/note`, a selection's `/selection/filters/status`. An entry without a pointer is a failure of the request as a whole. A `412` carries `record`.

| Status | Meaning |
|---|---|
| `401` | No working token |
| `403` | A scope that the token lacks, a policy's denial, or a table that is read-only for the user |
| `404` | A resource, operation, record, action or run out of the caller's reach |
| `405` | A method that the path never takes |
| `406` | An action that answers with a file |
| `412` | The record changed since the version in `If-Match` |
| `422` | Invalid input or query |
| `428` | A write without `If-Match` |
| `429` | Over a rate limit; retry after `Retry-After` seconds |

The browser's pages answer validation otherwise, with the [Inertia errors](flash-and-errors.md#validation-errors); a client picks the shape of the route it calls.

## OpenAPI

`GET {panel}/api/openapi.json` is an OpenAPI 3.1 document of what the panel opens: each resource's operations under a tag of its slug, their parameters, the JSON Schemas 2020-12 of their records, inputs, outcomes and runs, the problem details as a shared response, and the bearer scheme. An update's body requires none of its fields, as `PATCH` saves those it sends alone, and a resource that takes its own input describes that input's type. In a panel with tenants its server's URL holds a `{tenant}` variable. Generate a client from it, or compare it in CI to catch a change to what scripts read.

## See also

- How-to: [Serve an HTTP API](../rust/integrations/http-api.md)
- Reference: [Query strings](query.md)
- How-to: [Give clients access](../rust/integrations/access.md)
- Testing: [Test the HTTP API](../rust/testing/http-api.md)
