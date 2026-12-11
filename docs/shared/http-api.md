---
title: "HTTP API requests and responses"
description: Bearer HTTP endpoints, record projections, conditional writes, problem details and the OpenAPI description.
type: reference
related:
  - shared/query
  - shared/mcp-tools
  - integrations/http-api
  - integrations/access
prerequisites:
  - concepts/three-doors
roadmap: [P59]
---

The HTTP API exposes selected resource operations with bearer credentials. Resource scope, user policy, validation and write hooks apply to every request.

## Endpoints

| Method | Path below `{panel}/api` | Operation |
|---|---|---|
| GET | `/{resource}` | List |
| GET | `/{resource}/{key}` | Read |
| POST | `/{resource}` | Create |
| PATCH | `/{resource}/{key}` | Update |
| DELETE | `/{resource}/{key}` | Delete |
| POST | `/{resource}/actions/{action}` | Resource or bulk action |
| POST, DELETE | `/{resource}/{key}/relationships/{relation}` | Attach, associate, detach or dissociate |
| GET | `/runs/{id}` | Queued-run status |
| GET | `/search?search=…` | Search exposed resources |
| POST | `/actions/{action}` | Panel action |
| GET | `/openapi.json` | OpenAPI description |

`{panel}` includes tenant context where required. A nested resource uses `{panel}/api/{parent}/{parent_key}/{resource}`. Parent visibility is checked; another parent's record returns `404`. Paths and action IDs use the shared naming rules.

## Authentication

Send a personal access token or OAuth access token in `Authorization: Bearer …`. An absent, expired or revoked credential receives `401` and a challenge. Insufficient scope receives `403`; policies can also deny an otherwise valid grant. An unexposed resource or out-of-scope record isn't available to that caller.

```shell
curl 'https://shop.example.com/admin/api/orders?per_page=25'   --header "Authorization: Bearer $SHOP_API_TOKEN"   --header 'Accept: application/json'
```

Enable resource exposure using the [edition API guide](../rust/integrations/http-api.md). UI availability alone doesn't expose a resource to bearer clients.

## Query and representations

Lists accept table search, whitelisted sort and filters, grouping and the configured pagination mode. Parameters include `search`, `sort`, `filter[name]`, `page`, `cursor`, `per_page`, `group`, `summaries` and `read`. `read` names a tab or lens. [Query strings](query.md) defines bracket encoding and nesting limits.

Lists return paginator JSON with records in `data`; groups and summaries accompany requested results. List rows use the table projection, and individual reads use the View projection. Exposure can narrow fields further or supply a declared representation.

Action requests carry `selection` and `input`. Selection uses explicit keys or all matches with exclusions. Results include per-record outcomes and action data.

## Versions and preconditions

Record responses send an `ETag`. A matching `If-None-Match` read returns `304`. Send the current ETag as `If-Match` for PATCH, DELETE and version-requiring actions.

| Precondition | Response |
|---|---|
| Missing required token | `428 Precondition Required` |
| Stale token | `412 Precondition Failed`, with current representation |
| Matching token | Write proceeds through authorization and validation |

Failed preconditions write nothing. Keep ETags opaque, including their quoting; don't convert them into browser form-version numbers.

## Queued runs

A queued action returns `202 Accepted` and `Location: {panel}/api/runs/{id}`. The initiating user can read progress and completion data there. Another user gets `404`.

## Errors

Errors use `application/problem+json`. A validation error includes an `errors` list whose entries identify messages and JSON Pointers, such as `/shipping_country`. General errors don't need to identify an input field.

| Status | Meaning |
|---|---|
| 401 | Credential invalid |
| 403 | Scope or policy refusal |
| 404 | Resource, record, action or run unavailable |
| 412 | Version changed |
| 422 | Invalid input |
| 428 | Required version missing |
| 429 | Rate limited; respect `Retry-After` |

This differs from browser redirects and the [browser JSON validation envelope](flash-and-errors.md#validation-errors). Client adapters must select the representation for the endpoint they call.

## OpenAPI

GET `{panel}/api/openapi.json` describes exposed operations using OpenAPI 3.1 and the builders' JSON Schemas. Use it as the input to client generation and CI contract review. The [edition API guide](../rust/integrations/http-api.md) covers server configuration and export commands.

## See also

- Reference: [MCP tools](mcp-tools.md)
- How-to: [Manage client access](../rust/integrations/access.md)
- Reference: [Routes](routes.md)
- Testing: [Test HTTP API](../rust/testing/mcp.md)
