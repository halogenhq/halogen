---
title: HTTP API reference
description: The panel API's endpoints, query string, versions and preconditions, problem details and its OpenAPI document.
type: reference
related:
  - ai-and-apis/http-api
  - ai-and-apis/access
  - reference/routes
  - ai-and-apis/mcp-tools
prerequisites:
  - ai-and-apis/http-api
---

Every endpoint of a panel's HTTP API, which a panel serves with `Panel::api(Api::new())` for the resources and actions it [exposes](http-api.md).

## Endpoints

Paths are under the panel's path, as `/admin`, and under the tenant in a panel with tenants, as `/admin/acme`. Segments are kebab-case, as the panel's own routes are.

| Method | Path | Does | Opened by |
|---|---|---|---|
| `GET` | `{panel}/api/{resource}` | A page of the resource's list | `ApiAccess::read()` |
| `GET` | `{panel}/api/{resource}/{key}` | One record | `ApiAccess::read()` |
| `POST` | `{panel}/api/{resource}` | Creates a record | `create()` |
| `PATCH` | `{panel}/api/{resource}/{key}` | Updates a record | `update()` |
| `DELETE` | `{panel}/api/{resource}/{key}` | Deletes a record | `delete()` |
| `POST` | `{panel}/api/{resource}/actions/{action}` | Runs an action on a selection | `action::<A>()`, `bulk_action::<A>()` |
| `POST`, `DELETE` | `{panel}/api/{resource}/{key}/relationships/{relation}` | Attaches or associates, detaches or dissociates | `relation_manager::<M>()` |
| `GET` | `{panel}/api/runs/{id}` | A queued action's status and outcome | A queued action |
| `GET` | `{panel}/api/search?search=` | The global search | `Api::search()` |
| `POST` | `{panel}/api/actions/{action}` | Runs an action that belongs to no resource | `Api::action::<A>()` |
| `GET` | `{panel}/api/openapi.json` | The OpenAPI 3.1 document | `Panel::api` |

`{key}` is the record's route key, as an order's number, `10263`. A [nested resource](../resources/nested-resources.md) is served only under its parent, `{panel}/api/{parent}/{parent_key}/{resource}`, whose `view` is checked first; a record under another parent is a `404`.

## Authentication

Every request carries a bearer credential, a [personal access token](access.md) or an OAuth access token:

```text
Authorization: Bearer shop_01JF8Z7W2M3K4Q5R6S7T8V9W0X...
```

| Status | When |
|---|---|
| `401` | No credential, or an expired or revoked one, with a `WWW-Authenticate` challenge |
| `403` | The credential lacks a scope (`insufficient_scope`), or the policy refuses the user |
| `404` | The record is outside the user's scope, under another tenant or parent, or a queued run belongs to someone else |

## Query strings

A list takes the panel's query string, each value checked against the table's own whitelists:

| Parameter | Example | Does |
|---|---|---|
| `search` | `search=aria` | The table's search |
| `sort` | `sort=-placed_at` | A sortable column, `-` first for descending |
| `filter[x]` | `filter[status]=pending` | A filter of the table, by name |
| `page`, `cursor` | `page=2` | The page, or the next page's cursor where the table pages by cursor |
| `per_page` | `per_page=50` | Rows a page, from the table's choices |
| `group` | `group=status` | One of the table's groupings |
| `summaries` | `summaries=1` | Adds the table's summaries |
| `read` | `read=pending` | A list tab or a lens, by name |

## Responses

A list's body is the framework's paginator JSON, left as is, with the groups and summaries beside it when asked for. A record's representation is the View page's projection for one record and the table's for a list, narrowed by `visible_to` and `without_fields`, or the type that `representation::<R>()` names:

```json
{
  "data": [
    { "number": "10263", "status": "pending", "total": "129.00", "placed_at": "2026-12-08T14:20:00Z" }
  ],
  "current_page": 1,
  "per_page": 25,
  "next_page_url": "https://shop.example.com/admin/api/orders?page=2"
}
```

A run of an action answers each record's outcome and the action's data. A [queued action](../actions/queued-actions.md) answers `202 Accepted` with `Location: {panel}/api/runs/{id}`, which reports the batch's status and, once it ends, its outcome.

## Versions and preconditions

A record carries its version token as its `ETag`, and a `GET` with `If-None-Match` answers `304 Not Modified` while the record is unchanged.

`PATCH`, `DELETE`, and an action that requires a version need `If-Match` with the record's `ETag`:

| Request | Status |
|---|---|
| No `If-Match` | `428 Precondition Required` (RFC 6585) |
| A stale `ETag` | `412 Precondition Failed` (RFC 9110), with the current representation |
| The current `ETag` | The write runs |

## Errors

Every error is `application/problem+json` (RFC 9457). A validation failure is a `422` whose `errors` list holds one entry per failed input, each with a JSON Pointer to it, or a general entry when no input fits:

```json
{
  "type": "about:blank",
  "title": "Unprocessable Content",
  "status": 422,
  "errors": [
    { "pointer": "/shipping_country", "detail": "The shipping country field is required." }
  ]
}
```

| Status | When |
|---|---|
| `401` | No valid credential |
| `403` | A missing scope, or the policy refuses |
| `404` | No such record for this user, or a resource or action that isn't exposed |
| `412` | A stale `If-Match` |
| `422` | Validation failed |
| `428` | `If-Match` is required |
| `429` | Over the rate limit, with `Retry-After` |

## The OpenAPI document

`GET {panel}/api/openapi.json` serves an OpenAPI 3.1 document of what the panel exposes, built at boot from the same JSON Schemas 2020-12 as the [MCP tools](mcp-tools.md), so the API and MCP describe one shape. Write it to a file for CI or a client generator:

```shell
laravel halogen:openapi
```

## See also

- Guide: [Serve an HTTP API](http-api.md)
- Guide: [Give AI clients access](access.md)
- Reference: [Routes and query strings](../reference/routes.md)
- Testing: [Test the MCP server, the API and the assistant](../testing/ai-and-api.md)
