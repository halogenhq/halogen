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

A panel's HTTP API answers scripts in JSON. A script sends a personal access token or an OAuth access token and acts as the token's user: each call passes the user's policies, the resource's scope and the form's validation, as a click in the panel does. A resource opens each operation apart, and a token may hold fewer rights than its user. The [edition guide](../rust/integrations/http-api.md) shows how a resource opens them.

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
| `POST` | `/actions/{action}` | Run an action of a page or of the panel itself |
| `GET` | `/openapi.json` | The OpenAPI document |

With tenants, the tenant's segment follows the panel's, as in `/admin/{tenant}/api`, unless each tenant has a host of its own. A credential that its user [limited to some tenants](../rust/integrations/access.md#limit-a-token-to-some-tenants) gets a `404` from any other. A nested resource lives under its parent's record, at `/{parent}/{parent_key}/{resource}`. The API reads that parent through its scope and `view` first, and answers `404` for a child of another parent. The [naming rule](routes.md) gives slugs, action names and relations their spelling.

A closed operation and an unknown path both answer `404`. A known path answers a method that it never takes, such as `PUT /{resource}`, with `405` and an `Allow` header.

## Authentication

Put the token in `Authorization: Bearer`:

```shell
curl 'https://shop.example.com/admin/api/orders?per_page=25' \
  --header "Authorization: Bearer $SHOP_API_TOKEN" \
  --header 'Accept: application/json'
```

Without a token, or with one that is unknown, expired or revoked, the answer is a `401`. Its challenge names the API's metadata (RFC 9728):

```text
WWW-Authenticate: Bearer resource_metadata="https://shop.example.com/.well-known/oauth-protected-resource/admin/api", scope="read"
```

The metadata's `resource` is the API's URL that the script called, the panel's or a tenant's. With the panel's [OAuth server](../rust/integrations/oauth.md), `authorization_servers` names it, and a client asks the user for a token with that URL as its `resource` (RFC 8707). An OAuth token works at the URL that it was issued for alone, so the API answers one for the MCP server, or for another tenant's API, with the same `401`.

| Scope | Opens |
|---|---|
| `read` | Lists, records and search |
| `write` | Creates, updates and relationships |
| `delete` | Deletes |
| `actions` | Actions |

A token that lacks the scope gets a `403` whose challenge names it: `Bearer error="insufficient_scope", scope="actions"`. A policy's denial is a `403` too, with the policy's message in `detail`.

## Lists

| Parameter | Takes |
|---|---|
| `search` | Text for the list's search |
| `sort` | Comma-separated sortable columns, each `-col` from the highest value down |
| `filter[name]` | A filter's value, `filter[name][]` for several, `filter[name][key]` for a filter's fields |
| `page`, `cursor` | The page of a numbered list, or the cursor of a cursor-paginated one |
| `per_page` | One of the list's page sizes, at most 50 |
| `group` | One of the list's groups, `-group` from the highest value down |
| `read` | One of the list's tabs or lenses, by name |
| `summaries` | `true` for the summaries of the columns that the list sums up |

[Query strings](query.md) defines the brackets and their limits. A lens answers with its own columns, and takes its own filters, sorts and groups. A parameter that names a filter, sort, group or read that the list doesn't offer this user answers `422`. Its errors name the parameter in `detail` and carry no `pointer`, which locates a value of the body.

No search, filter, sort, group or summary reads a field that the resource keeps out of the API. Keeping out a foreign key keeps out its relationship as well: without `customer_id`, `customer__name` leaves the list and every query.

A page of records is the framework's paginator. Each item of `data` holds the columns of the list or the lens, or the resource's own representation:

```json
{
  "data": [{ "number": "10263", "status": "processing", "total": "128.50" }],
  "current_page": 1,
  "last_page": 1,
  "per_page": 25,
  "total": 1
}
```

Two members join it when the request asks for them:

- `groups`, on a grouped page: each group's `key`, `title`, `start` and `count`.
- `summaries`, with `summaries=true` on a list that sums up a column: each column's sums, averages, counts and ranges, over the page and over every match.

`next_page_url` and the paginator's other links repeat the request's query with a `page` or `cursor` of their own, so following them keeps the search, filters, sort and group.

With a representation, a list leaves out each record that the user may list but not view. A representation holds no field that the resource keeps out, or that the panel hides from the user.

## Records

`GET /{resource}/{key}` answers the fields of the View page, or the representation. It leaves out what the resource keeps out, the relationship of a kept-out foreign key, and what the user's policies hide. `Cache-Control: private, no-cache` has a client ask again before each reuse.

The policy alone decides whether the user reads a record: by its `view`, or by its `update` where it has no `view`. A resource without a View page answers its records too, so leaving the page out hides none of them.

`ETag` carries the record's version as a strong entity tag. Send it back as it came, quotes included, and read no meaning into its text. `If-None-Match` with the current tag answers `304` with no body. A resource that checks no version sends no `ETag`.

| Request | Answer |
|---|---|
| `POST /{resource}` | `201` with the record, its `ETag` and its URL in `Location`. The body is empty when the user may not read what they created |
| `PATCH /{resource}/{key}` | `200` with the record and its new `ETag`. The body names the fields to change, and requires none |
| `DELETE /{resource}/{key}` | `204` |

## Preconditions

`PATCH`, `DELETE` and an action that requires the record's version read `If-Match`:

| `If-Match` | Answer |
|---|---|
| Absent | `428 Precondition Required`, and nothing is written |
| Another version's tag | `412 Precondition Failed`, with the current record in `record` and its `ETag`, and nothing is written |
| The record's tag | The write authorizes, validates and runs its hooks. It checks the version again on the locked record, so a save that lands in between is a `412` too |
| `*` | The write runs on any version |

A bulk action that requires versions takes `keys` and one tag for each, as `"tag1", "tag2"`. A record without a tag answers `428`, and one with another version's tag `412`, before any record runs. A weak tag, `W/"..."`, matches nothing.

## Actions

`POST /{resource}/actions/{action}` names the records in `selection` and the action's fields in `input`:

```json
{
  "selection": { "all": true, "read": "processing", "except": ["10270"] },
  "input": {}
}
```

| `selection` | Runs on |
|---|---|
| `{ "keys": ["10263"] }` | The records with these keys; one key at most for an action of one record |
| `{ "all": true, "filters", "search", "read", "except" }` | Every record that the list's filters, search and read find, but those of `except`, up to the list's selection limit |
| Absent | No record, for an action of the resource as a whole |

The answer gives each selected record's outcome, and the data that the action returns:

```json
{
  "records": [
    { "key": "10263", "title": "10263", "outcome": "succeeded" },
    { "key": "10264", "title": "10264", "outcome": "rejected", "reason": "The order has shipped." }
  ],
  "data": null
}
```

| `outcome` | Means |
|---|---|
| `succeeded` | The action ran on the record |
| `rejected` | The user can't reach the record, or the action refused it |
| `failed` | The action failed, and its writes rolled back |
| `notAttempted` | The run stopped before the record, or rolled it back with the rest |

`POST /actions/{action}` takes `input` alone and answers `data` alone, since its action runs on no record.

The call itself is the confirmation, so a run asks for none. An action that answers with a file is a `406`, and one behind a recent password confirmation a `423`, since no token holds a password.

## Queued runs

A queued action checks its run, then answers `202`:

```text
HTTP/1.1 202 Accepted
Location: https://shop.example.com/admin/api/runs/0198c3a0-7d6e-7c41-9a55-2f1f6f2f7a10
```

Its body is `{ "run": "..." }`, with the same URL, where `GET` reads the run:

```json
{ "id": "0198c3a0-7d6e-7c41-9a55-2f1f6f2f7a10", "action": "mark-selected-as-shipped", "status": "finished", "progress": 100,
  "records": [{ "key": "10263", "outcome": "succeeded" }] }
```

`status` is `queued`, `finished` or `cancelled`, and `progress` runs from 0 to 100. `records` arrives once the run ends. Only the user who started the run reads it, within a day and in the panel and tenant where it started. Every other `GET` is a `404`.

## Relationships

`POST /{resource}/{key}/relationships/{relation}` links the records of `keys` as the relation manager's attach or associate does. `input` holds the values that its attach form asks for. The answer is a `204`.

`DELETE` takes `keys` too, and unlinks through the manager's detach or dissociate. It answers each record's outcome, as an action does. A record that the manager can't link is a `422` at `/keys`, and a manager without the operation a `403`.

## Errors

An error is an RFC 9457 problem, in `application/problem+json`. `title` is the status's reason and `detail` the error's public message, worded as Laravel words it:

```json
{
  "title": "Unprocessable Entity",
  "status": 422,
  "detail": "The shipping country field is required.",
  "errors": [{ "detail": "The shipping country field is required.", "pointer": "/shipping_country" }]
}
```

The public message is what the error's author wrote for the user, without the context that the code added for its log. A server's failure gives `detail` under `APP_DEBUG` alone, unless the code raised it with a message for the user. A `detail` that would repeat `title` is left out.

A `422` lists each failure in `errors`. Its `pointer` is a JSON Pointer (RFC 6901) into the body, such as `/shipping_country`, `/input/note` or `/selection/filters/status`. An entry without one concerns the request as a whole. A `412` adds `record`.

| Status | Meaning |
|---|---|
| `401` | No working token |
| `403` | A scope that the token lacks, a policy's denial, or a table that is read-only for the user |
| `404` | A resource, operation, record, action or run out of the caller's reach |
| `405` | A method that the path never takes |
| `406` | An action that answers with a file |
| `412` | The record changed since the version in `If-Match` |
| `422` | Invalid input or query |
| `423` | An action that asks for the user's password |
| `428` | A write without `If-Match` |
| `429` | Over a rate limit; retry after `Retry-After` seconds |

The panel's own pages report failed validation as [Inertia errors](flash-and-errors.md#validation-errors) instead.

## OpenAPI

`GET {panel}/api/openapi.json` describes what the panel opens, as OpenAPI 3.1 with JSON Schema 2020-12. Every token of the panel reads the same document.

| Part | Describes |
|---|---|
| Paths | Each resource's open operations, under a tag of its slug, with their parameters |
| `{resource}.row`, `{resource}.record` | A list's row and a record, by the types of the columns that they show. A resource with a representation has that type's schema instead |
| Bodies | The form's fields, or the resource's own input type. `PATCH` requires none of them |
| Answers | The page of records, an action's result, a run and the problems, as components that the operations share |
| Security | The bearer scheme |

A record's schema requires no property, since policies may hide any of them from a user. A related record's column takes `null`, as a record may relate none. An integer that may be larger than JavaScript holds is an integer or text. A value that the application's code computes or formats may be anything. An action's `input` is an object whose fields the document doesn't name, as they depend on the user.

The server's URL holds a `{tenant}` variable in a panel with tenants. Generate a client from the document, or compare it in CI to see what a change does to scripts.

## See also

- How-to: [Serve an HTTP API](../rust/integrations/http-api.md)
- Reference: [Query strings](query.md)
- How-to: [Give clients access](../rust/integrations/access.md)
- Testing: [Test the HTTP API](../rust/testing/http-api.md)
