---
title: "HTTP API requests and responses"
description: The panel API's routes, bearer authentication, list queries, ETag preconditions, action selections, queued runs, problem details, limits and OpenAPI document.
type: reference
related:
  - integrations/http-api
  - shared/query
  - integrations/access
  - shared/ai-tools
prerequisites:
  - concepts/three-doors
roadmap: [P59]
---

A panel's HTTP API answers scripts in JSON. A script sends a personal access token or an OAuth access token and acts as the token's user. Each call passes the panel's access check, the user's policies, the resource's scope and the form's validation, as a click in the panel does. A resource opens each operation apart, and a token may hold fewer rights than its user. Your language's [HTTP API guide](../rust/integrations/http-api.md) shows how a resource opens them, and `contract/v1/api.schema.json` describes the success bodies.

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

`/search` answers when the panel opens its search, and `/actions/{action}` for the actions that the panel names. `GET` answers `HEAD` too. `actions`, `runs` and `search` are the API's own segments, so no resource that the API opens takes them as its slug.

With tenants, the tenant's segment follows the panel's, as in `/admin/{tenant}/api`, unless each tenant has a host of its own. A credential that its user [limited to some tenants](../rust/integrations/access.md#limit-a-token-to-some-tenants) gets a `404` from any other tenant, as does a tenant that the user doesn't belong to, so a credential can't tell which tenants exist.

A nested resource lives under its parent's record, at `/{parent}/{parent_key}/{resource}`, and has no path of its own. The API reads that parent through its scope and its `view` first, and answers `404` for a child of another parent.

Slugs, action names and relations are kebab-case words that the [naming rule](schema.md#identifiers) derives. A `{key}` is the record's route key, which may be a slug rather than the primary key. A closed operation and an unknown path both answer `404`. A known path answers a method that it never takes, such as `PUT /{resource}`, with `405` and an `Allow` header, as `Allow: GET, HEAD, POST`.

## Authentication

Send the token in `Authorization: Bearer`:

```shell
curl 'https://shop.example.com/admin/api/orders?per_page=25' \
  --header "Authorization: Bearer $SHOP_API_TOKEN" \
  --header 'Accept: application/json'
```

A request without a token gets a `401`, whatever it accepts and whatever its path, a path without a route included. Its challenge names the API's metadata (RFC 9728):

```text
WWW-Authenticate: Bearer resource_metadata="https://shop.example.com/.well-known/oauth-protected-resource/admin/api", scope="read"
```

A token that is unknown, expired, revoked or for another server gets the same `401`, whose challenge ends with `error="invalid_token"`.

The metadata answers at that URL, at most 60 times a minute from one network, an IPv4 address or an IPv6 `/64`, with `Cache-Control: public, max-age=3600`. Its `resource` is the API's URL that the script called, the panel's or a tenant's. With the panel's [OAuth server](../rust/integrations/oauth.md), `authorization_servers` names the panel's URL, and a client asks the user for a token with the API's URL as its `resource` (RFC 8707). An OAuth token works only at the URL that it was issued for, so the API refuses one for the MCP server, or for another tenant's API, as `invalid_token`.

| Scope | Opens |
|---|---|
| `read` | Lists, records and search |
| `write` | Creates, updates and relationships |
| `delete` | Deletes |
| `actions` | Actions |

A scope may be narrowed to one resource, as `read:orders`. A token that lacks the scope gets a `403` whose challenge names it with the metadata's URL, as `Bearer error="insufficient_scope", scope="actions"`. `POST /actions/{action}` needs `actions` over every resource. A policy's denial is a `403` too, with the policy's message in `detail`.

## Lists

| Parameter | Takes |
|---|---|
| `search` | Text for the list's search |
| `sort` | At most five comma-separated sortable columns, each `-col` from the highest value down |
| `filter[name]` | A filter's value, `filter[name][]` for several, `filter[name][key]` for a filter's fields |
| `page`, `cursor` | The page of a numbered list, or the cursor of a cursor-paginated one |
| `per_page` | A page size: the largest of the list's sizes that doesn't pass it, at most 50 |
| `group` | One of the list's groups, `-group` from the highest value down |
| `read` | One of the list's tabs or lenses, by name |
| `summaries` | `true` or `1` for the summaries of the columns that the list summarizes |

[Query strings](query.md) defines the brackets and their limits. A lens answers with its own columns, and takes its own filters, sorts and groups. A filter, sort, group or `read` that the list doesn't offer this user, and a `search` of a list that searches nothing, answer `422`. Its errors name the parameter in `detail`, as ``"`filter[status]`: `status` isn't a filter of these records."``, and carry no `pointer`, which locates a value of the body.

No search, filter, sort, group or summary reads a field that the resource keeps out of the API. Keeping out a foreign key keeps out its relationship as well: without `customer_id`, `customer__name` leaves the list and every query.

A list answers a page of records in the shape of the framework's paginator, whose keys follow the list's pagination, as [Paginators](records.md#paginators) lists them, with `Cache-Control: private, no-cache`. A page of a list that counts its records:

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
    { "url": "https://shop.example.com/admin/api/orders?per_page=25&page=1", "label": "1", "page": 1, "active": true },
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

`data`, `per_page`, `next_page_url` and `prev_page_url` are always present, the two URLs `null` where no page follows or precedes. `from` and `to` are `null` on an empty page. A list that doesn't count its records leaves out `total`, `last_page` and `links`, and a cursor-paginated list carries `next_cursor` and `prev_cursor` in place of the page numbers. The page's URLs repeat the request's query with a `page` or `cursor` of their own, so following them keeps the search, filters, sort and group.

Two members join the page when the request asks for them:

- `groups`, on a grouped page: each group's `key`, `title`, `start` and `count`, and its `summaries` when the list summarizes columns. `key` and `title` are `null` for the records without a value.
- `summaries`, with `summaries=true` on a list that summarizes a column: `all`, over every match, and `page`, over the page's records, which a list of one page leaves out. A summary of no values is `null`.

Each item of `data` holds the columns of the list or the lens, by their column names, or the resource's own representation. A column that the user doesn't see is absent from the item, never `null`. With a representation, a list leaves out each record that the user may list but not view.

## Records

`GET /{resource}/{key}` answers the fields of the View page, or the representation, by their column names. It leaves out what the resource keeps out, the relationship of a kept-out foreign key, what the user's policies hide, and the record's version, which travels in `ETag`. `Cache-Control: private, no-cache` has a client ask again before each reuse.

The policy alone decides whether the user reads a record: by its `view`, or by its `update` where it has no `view`. A resource without a View page answers its records too, so leaving the page out hides none of them.

`ETag` carries the record's version as a strong entity tag. Send it back as it came, quotes included, and read no meaning into its text. `If-None-Match` with the current tag answers `304` with no body. A resource that checks no version sends no `ETag` and needs no `If-Match`.

| Request | Answer |
|---|---|
| `POST /{resource}` | `201` with the record, its `ETag` and its URL in `Location`. The body is empty when the user may not read what they created |
| `PATCH /{resource}/{key}` | `200` with the saved record and its `ETag`, or `204` when the save moved the record out of what the user may read. The body names the fields to change, and requires none |
| `DELETE /{resource}/{key}` | `204` |

A write's body is a JSON object of the form's fields, or of the resource's own input type, by their names. A field that the write doesn't take, one that the resource keeps out among them, is a `422` at its pointer, as `/fee`. A body over 4 MiB is a `413`.

## Preconditions

`PATCH`, `DELETE` and an action that requires the record's version read `If-Match`:

| `If-Match` | Answer |
|---|---|
| Absent | `428 Precondition Required`, and nothing is written |
| Another version's tag | `412 Precondition Failed`, with the current record in `record` and its `ETag`, and nothing is written |
| The record's tag | The write authorizes, validates and runs its hooks. It checks the version again on the locked record, so a save that lands in between is a `412` too |
| `*` | The write runs on the version that the record holds |

A tag names its record as well as its version, so one header can carry the tags of several records. A bulk action that requires versions takes one tag for each key, as `"tag1", "tag2"`, or `*`. A key without its tag answers `428`, and a tag of another version `412`, before any record runs. A weak tag, `W/"..."`, matches nothing.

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
| `{ "keys": ["10263"] }` | The records with these route keys, one at most for an action of one record |
| `{ "all": true, "filters", "search", "read", "except" }` | Every record that the list's filters, search and read find, but those of `except`, up to the list's selection limit |
| Absent | No record, for an action of the resource as a whole |

`keys` stands alone: a selection with `keys` takes neither `all` nor what narrows it. A record action without a key is a `422` at `/selection/keys`, and a value of the selection that the list refuses is a `422` under `/selection`, as `/selection/filters/status`. `input` is an object, or absent for an action without fields.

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
| `succeeded` | The action ran on the record, and its writes stay |
| `rejected` | The user can't reach the record, the action's checks refused it, it changed since it was selected, or the action skipped it |
| `failed` | The action failed on the record, and its writes rolled back |
| `notAttempted` | The run stopped before the record, or rolled it back with the rest of an atomic run |

`records` is empty for an action of the resource as a whole, and `data` is `null` when the action returns none. `key` is the route key as the selection sent it. `title` and `reason` are present when the run gives them, and a resource that keeps fields out of the API gives no `title`.

`POST /actions/{action}` takes `input` alone and answers `data` alone, since its action runs on no record.

The call itself is the confirmation, so a run asks for none. An action that answers with a file is a `406`, and one behind a recent password confirmation a `423`, since no token holds a password.

## Queued runs

A queued action, of a resource or of a page, checks its run and then answers `202`:

```text
HTTP/1.1 202 Accepted
Location: https://shop.example.com/admin/api/runs/0198c3a0-7d6e-7c41-9a55-2f1f6f2f7a10
Cache-Control: no-store
```

Its body is `{ "run": "..." }`, with the same URL, where `GET` reads the run:

```json
{ "id": "0198c3a0-7d6e-7c41-9a55-2f1f6f2f7a10", "action": "mark-selected-as-shipped", "status": "finished", "progress": 100,
  "records": [{ "key": "10263", "outcome": "succeeded" }] }
```

`status` is `queued`, `finished` or `cancelled`, and `progress` runs from 0 to 100. `records` is absent until the run ends. Only the user who started the run reads it, for a day, in the panel and the tenant where it started. Every other `GET` is a `404`.

## Relationships

`POST /{resource}/{key}/relationships/{relation}` links the records of `keys` as the relation manager's attach or associate does. `input` holds the values that its attach form asks for. The answer is a `204`.

`DELETE` takes `keys` too, and unlinks through the manager's detach or dissociate. It answers each record's outcome, as an action does, with `data` `null`. Both need the `write` scope.

Empty `keys` and a record that the manager can't link are a `422` at `/keys`, and a field of the attach form a `422` under `/input`. A manager that the API doesn't open is a `404`, and one without the operation for this user a `403`.

## Errors

An error is an RFC 9457 problem, in `application/problem+json`. It has no `type`, which stands for `about:blank`, so `title` is the status's reason phrase. `detail` is the error's public message, worded as Laravel words it:

```json
{
  "title": "Unprocessable Entity",
  "status": 422,
  "detail": "The shipping country field is required.",
  "errors": [{ "detail": "The shipping country field is required.", "pointer": "/shipping_country" }]
}
```

The public message is what the error's author wrote for the user, without the context that the code added for its log. A server's failure gives `detail` under `APP_DEBUG` alone, unless the code raised it with a message for the user. A `detail` that would repeat `title` is left out.

A `422` lists each failed input once in `errors`, with its first message. Its `pointer` is a JSON Pointer (RFC 6901) into the body, such as `/shipping_country`, `/input/note` or `/selection/filters/status`. An entry without one concerns the request as a whole, or a parameter of the query. `errors` is absent from every other status, and `record` belongs to a `412` alone.

| Status | Meaning |
|---|---|
| `401` | No working token |
| `403` | A scope that the token lacks, the panel's access check, a policy's denial, or a table that is read-only for the user |
| `404` | A resource, operation, record, action or run out of the caller's reach |
| `405` | A method that the path never takes |
| `406` | An action that answers with a file |
| `412` | A record that changed since the version in `If-Match` |
| `413` | A body over 4 MiB |
| `422` | Invalid input or query |
| `423` | An action that asks for the user's password |
| `428` | A write without `If-Match` |
| `429` | Over a rate limit; retry after `Retry-After` seconds |

The panel's own pages report failed validation as [Inertia errors](flash-and-errors.md#validation-errors) instead.

## Limits

| Limit | Default |
|---|---|
| Calls of one user, across their tokens | 120 a minute |
| Writes and action runs among those calls | 30 a minute |
| Calls from one network, before the token is read | 600 a minute |
| Searches of one user | 60 a minute |
| Records on a page | 50 |
| A request's body | 4 MiB |
| A queued run's status | A day after it starts |

The panel sets the first two. A call over a limit is a `429` with `Retry-After`.

## OpenAPI

`GET {panel}/api/openapi.json` describes what the panel opens, as OpenAPI 3.1 with JSON Schema 2020-12. Every token of the panel reads the same document, in English, the fallback locale, whatever the user's language. The panel's `halogen:openapi` command writes it to a file.

| Part | Describes |
|---|---|
| Paths | Each resource's open operations, under a tag of its slug, with their parameters |
| `{resource}.row`, `{resource}.record` | A list's row and a record, by the types of the columns that they show. A resource with a representation has that type's schema instead |
| Bodies | The form's fields, or the resource's own input type. `PATCH` requires none of them |
| Answers | The page of records, an action's result, a run and the problems, as components that the operations share |
| Security | The bearer scheme |

A record's schema requires no property, since policies may hide any of them from a user. A related record's column takes `null`, as a record may relate to none. An integer that may pass `2^53 - 1`, the largest that JavaScript holds exactly, is an integer or text, and a key past it arrives as text. A value that the application's code computes or formats may be anything. An action's `input` is an object whose fields the document doesn't name, as they depend on the user.

The server's URL holds a `{tenant}` variable in a panel with tenants. Generate a client from the document, or compare it in CI to see what a change does to scripts.

## See also

- How-to: [Serve an HTTP API](../rust/integrations/http-api.md)
- Reference: [Query strings](query.md)
- How-to: [Give clients access](../rust/integrations/access.md)
- Testing: [Test the HTTP API](../rust/testing/http-api.md)
