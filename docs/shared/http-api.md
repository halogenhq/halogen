---
title: HTTP API reference
description: Look up HTTP API endpoints, list parameters, response representations, version preconditions, errors and the OpenAPI document.
type: reference
related:
  - integrations/http-api
  - integrations/access
  - reference/routes
  - testing/mcp
prerequisites:
  - integrations/http-api
---

The HTTP API exposes the resource operations selected by `ApiAccess`, with bearer authentication, HTTP version preconditions and problem-detail errors.

| Method | Path | Operation | Exposure |
|---|---|---|---|
| `GET` | `{panel}/api/{resource}` | List records | `ApiAccess::read()` |
| `GET` | `{panel}/api/{resource}/{key}` | Read a record | `ApiAccess::read()` |
| `POST` | `{panel}/api/{resource}` | Create a record | `create()` |
| `PATCH` | `{panel}/api/{resource}/{key}` | Update a record | `update()` |
| `DELETE` | `{panel}/api/{resource}/{key}` | Delete a record | `delete()` |
| `POST` | `{panel}/api/{resource}/actions/{action}` | Run a resource action | `action::<A>()`, `bulk_action::<A>()` |
| `POST`, `DELETE` | `{panel}/api/{resource}/{key}/relationships/{relation}` | Attach, associate, detach or dissociate | `relation_manager::<M>()` |
| `GET` | `{panel}/api/runs/{id}` | Read a queued run | A queued action |
| `GET` | `{panel}/api/search?search=` | Search resources | `Api::search()` |
| `POST` | `{panel}/api/actions/{action}` | Run an action without a resource | `Api::action::<A>()` |
| `GET` | `{panel}/api/openapi.json` | Read the OpenAPI document | `Panel::api` |

## Paths and resource keys

`{panel}` is the panel prefix, such as `/admin`. Tenant panels include the tenant, such as `/admin/acme`. Resource and action segments are kebab-case. `{key}` is the resource's route key, for example an order number, `10263`.

[Nested resources](../rust/resources/nested-resources.md) use `{panel}/api/{parent}/{parent_key}/{resource}`. The parent must pass its `view` check; a record belonging to another parent receives `404`.

## Authentication

Each request sends a [personal access token](../rust/integrations/access.md) or OAuth access token as a bearer credential:

```text
Authorization: Bearer shop_01JF8Z7W2M3K4Q5R6S7T8V9W0X...
```

An absent, expired or revoked credential receives `401` with a `WWW-Authenticate` challenge. A missing scope receives `403` with `insufficient_scope`; policy refusal can also produce `403`. A record outside the user's query scope or under another tenant is not found.

## Query strings

List parameters use the table's declared search, filters, sorts, groupings and pagination options:

| Parameter | Example | Meaning |
|---|---|---|
| `search` | `search=aria` | Table search |
| `sort` | `sort=-placed_at` | Sortable column; leading `-` means descending |
| `filter[x]` | `filter[status]=pending` | Named filter value |
| `page`, `cursor` | `page=2` | Page number or cursor, according to pagination mode |
| `per_page` | `per_page=50` | Page size from the table's choices |
| `group` | `group=status` | Declared grouping |
| `summaries` | `summaries=1` | Include summaries |
| `read` | `read=pending` | Named list tab or lens |

## Responses

Lists return the framework's paginator JSON, with records in `data` and metadata determined by pagination mode. Requested groups and summaries accompany the paginator. List records use the table's projection; individual records use the View page's projection. Both respect `visible_for` and `without_fields`, unless `representation::<R>()` supplies a custom representation.

Action requests carry `selection` and `input`. Selections take `{ keys }` or `{ all, filters, search, except }`. Responses contain per-record outcomes and the action's data.

A [queued action](../rust/actions/queued-actions.md) returns `202 Accepted` with `Location: {panel}/api/runs/{id}`. The starter can read that URL for status and completion results. Another user receives `404`.

## Versions and preconditions

Record responses send the version token as an `ETag`. A matching `If-None-Match` on a read receives `304 Not Modified`.

Send the current `ETag` in `If-Match` for `PATCH`, `DELETE` and any action requiring a version:

| Precondition | Result |
|---|---|
| Missing | `428 Precondition Required` |
| Stale | `412 Precondition Failed`, with the current representation |
| Current | The write proceeds through the resource's checks |

Failed preconditions leave the record untouched.

## Errors

Errors use `application/problem+json`, following RFC 9457. A validation response has an `errors` list with a message and JSON Pointer for each failed input, such as `/shipping_country`. Errors unrelated to a specific input have a general entry.

| Status | Meaning |
|---|---|
| `401` | No valid bearer credential |
| `403` | Insufficient scope or policy denial |
| `404` | Record, run, resource or action unavailable to this caller |
| `412` | Stale `If-Match`, following RFC 9110 |
| `422` | Input validation failed |
| `428` | Required `If-Match` missing, following RFC 6585 |
| `429` | Rate limit exceeded; `Retry-After` gives retry timing |

## OpenAPI document

`GET {panel}/api/openapi.json` returns the OpenAPI 3.1 description of exposed operations. It is built at boot from the typed builders' JSON Schemas 2020-12, shared with [MCP tools](../rust/testing/mcp.md). Export it for CI or client generators with:

```shell
laravel halogen:openapi
```

## See also

- Guide: [Serve an HTTP API](../rust/integrations/http-api.md)
- Guide: [Give AI clients access](../rust/integrations/access.md)
- Reference: [Routes and query strings](../rust/reference/routes.md)
- Testing: [Test the MCP server, the API and the assistant](../rust/testing/mcp.md)
