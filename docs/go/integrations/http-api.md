---
title: Serve an HTTP API
description: Open chosen resource operations to scripts as JSON over HTTP in Go, with personal access tokens, ETag preconditions, problem details and an OpenAPI document.
type: how-to
related:
  - shared/http-api
  - integrations/access
  - testing/http-api
  - integrations/mcp-server
prerequisites:
  - integrations
  - concepts/three-doors
---

Let a warehouse script list pending orders, ship a selection and correct a delivery note. The script sends a staff member's [personal access token](access.md), and each operation needs the resource to open it and the user's policy to allow it. [HTTP API requests and responses](../../shared/http-api.md) describes the wire format.

## Enable the API

Give the panel its token store and pass `api.New()` to `API`. This panel keeps the team's pages and adds the API over the orders and the customers:

::include[../../../go/examples/shop/docs/integrations/http-api/admin/panel.go#integrations/http-api/1]{meta='title="admin/panel.go"'}

The API lives at `{panel}/api`, or `{panel}/{tenant}/api` in a panel with tenants. Shop's orders answer at `/admin/api/orders` for the list and `/admin/api/orders/{number}` for an order. An unknown path under the API answers a `404` problem, never the login page.

The API's routes run outside the panel's session, CSRF and Inertia middleware. They take a bearer credential, at most 600 calls a minute from one address and bodies up to 4 MB. The panel's OAuth tokens are issued for its MCP server alone, so the API takes personal access tokens only. Without their store, `Register` returns an error:

```text
halogen: the admin panel: its API takes personal access tokens, which the panel keeps none of: add AccessTokens(ai.NewAccessTokens("halogen_access_tokens")), whose table halogen:install --ai writes
```

A missing, unknown, expired or revoked token gets a `401`. Its `WWW-Authenticate` challenge names the metadata at `/.well-known/oauth-protected-resource/admin/api`, and `error="invalid_token"` for a token that the panel doesn't take.

## Open a resource's operations

A resource opens nothing to the API until its `API` function returns an access. The orders open their reads, their updates, both shipping actions and the items' manager:

::include[../../../go/examples/shop/docs/integrations/http-api/admin/orders.go#integrations/http-api/3]{meta='title="admin/orders.go"'}

The warehouse reads the orders, corrects them and ships them, and never learns who on the team took one: `WithoutFields(&o.UserID)` keeps that column out. `Update` opens the fields that the user may write on the edit page. To take a narrower body, [declare an input](#shape-what-scripts-read-and-write).

| Setter | Effect |
|---|---|
| `api.NewAccess()` | Opens nothing |
| `api.NewReadAccess()` | Opens listing and reading the records |
| `Create`, `Update`, `Delete` | Open `POST`, `PATCH` and `DELETE`, each alone |
| `Action[A]`, `BulkAction[A]` | Open the action at `/actions/{name}` |
| `RelationManager(&o.Items)` | Opens the manager's link and unlink |
| `WithoutFields(&o.UserID)` | Keeps the columns from every user's script |
| `Description(text)` | Describes the resource in the OpenAPI document |

The API's access is the resource's own, apart from its MCP access. The panel refuses to boot an access that opens an action, a delete or a relation manager that the resource doesn't run. It also refuses a resource open to the API whose slug is `actions`, `runs` or `search`.

A closed operation answers `404`, and an unknown method `405` with `Allow`. A token needs `read` to read, `write` to create, update and link, `delete` to delete and `actions` to run an action. A missing scope answers `403` with `error="insufficient_scope"` and the scope it needs. The user's policy still decides on each record.

## Read lists and records

`GET /admin/api/orders?read=processing` reads Shop's **Processing** tab. The list takes `search`, `sort=-total`, `filter[name]`, `group` and `summaries=true`, with `page` or `cursor` and a `per_page` that the list offers, 50 at most. A script starts from the list's defaults without its default tab, group or filters. A filter, sort, group or tab that the list doesn't offer answers `422`.

The paginator's `data` holds the table's columns. A grouped list adds `groups`, and `summaries=true` adds `summaries`.

`GET /admin/api/orders/10263` answers the View page's fields. Its strong `ETag` is the version that the edit page carries, quotes included, and a matching `If-None-Match` answers `304` with no body. A key outside the user's scope answers `404`, and a denied `View` a `403`.

`WithoutFields` also keeps out what would tell a hidden column's value:

- No script searches, filters, sorts, groups or sums by the column.
- A foreign key takes its relationship along. Without `&o.UserID`, the name of who took an order leaves the list, the record and every query.
- A function of the resource may read any column, so computed columns and entries leave the answers. A record's values come as its model serializes them, beside the entries of the relationships that stay.
- A run's outcomes, queued or not, carry no title.

## Write with the record's version

To correct the notes, send that field alone, with the tag from the read in `If-Match`:

```shell
curl -X PATCH https://shop.example.com/admin/api/orders/10263 \
  -H "Authorization: Bearer $SHOP_API_TOKEN" \
  -H 'If-Match: "WyIxMDI2MyIsM10"' \
  -H "Content-Type: application/json" \
  -d '{"notes": "Leave at the door"}'
```

The write is the edit page's: the `Update` ability, the form's rules, its hooks, its transaction and its [write events](../reference/events.md#write-events). The answer carries the record's new tag for the next edit.

- A write without `If-Match` answers `428`. A stale tag answers `412` with the current `record` and its `ETag`, which the script reads before it tries again.
- `If-Match: *` takes whatever version the record has. A resource with `WithoutVersionCheck` carries no tag and needs no precondition.
- A value that fails a rule, or names a field that the write doesn't take, answers `422` with JSON Pointers such as `/shipping_country`.

With `Create`, a `POST` to the collection answers `201` with `Location` and, when the user may read it, the record and its tag. A create refuses a resource whose required columns only the panel's pages fill. With `Delete`, a `DELETE` takes the update's preconditions, runs the resource's Delete action and answers `204`. A soft-deleted record goes to the trash.

## Run actions

Send the `selection` and the `input` to `POST /admin/api/orders/actions/{name}`. This request ships every processing order but 10270:

```shell
curl -X POST https://shop.example.com/admin/api/orders/actions/mark-selected-as-shipped \
  -H "Authorization: Bearer $SHOP_API_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"selection": {"all": true, "read": "processing", "except": ["10270"]}, "input": {}}'
```

A bulk action takes `keys`, or `all` with the list's `filters`, `search` and `read`, less the keys in `except`, up to the table's `MaxSelectableRecords`. A record action takes one key and a resource action none.

Halogen authorizes each record, validates the input and applies the action's rate limit. The answer holds the action's data and each record's outcome, `succeeded`, `rejected`, `failed` or `notAttempted`, with a reason where one applies. An error's pointer starts with `/input` or `/selection`.

A [versioned action](../resources/stale-saves.md#cover-other-edit-paths) needs `If-Match`, and a versioned bulk action needs its keys with one tag for each record. The request is the confirmation, so `RequiresConfirmation` asks the panel's users alone. An action that answers with a file is refused with `406` before it runs.

## Follow a queued run

A [queued action](../actions/queued-actions.md) answers `202` with its run in `Location`. `GET {panel}/api/runs/{id}` answers the run's action, progress and status, `queued`, `finished` or `cancelled`. A run that ended lists each record's outcome in `records`.

Only the user who started the run reads it, in the panel and tenant where it started. Anyone else gets a `404`, and so does the user a day later.

## Link related records

`RelationManager` opens what the [relation manager](../resources/relation-managers.md) offers its user. Shop's items manager needs an associate or a dissociate action before a script can link or unlink an item, and answers `403` without one.

`POST /admin/api/orders/10263/relationships/items` with `keys` attaches or associates the records, under the order's `Update` and the related policy, and answers `204`. An attach whose manager has a `JoinRowForm` takes the join row's values in `input`. The form validates them as the attach modal does, with pointers such as `/input/lead_time_days`, and any other link refuses a member of `input`. `DELETE` with `keys` detaches or dissociates each record and answers each one's outcome.

## Shape what scripts read and write

A marketplace feed needs a shape that a change to the table or the View page leaves alone. `ProductFeedItem` and `PriceUpdate` are the reader's own structs, beside the resource:

::include[../../../go/examples/shop/docs/integrations/http-api/admin/products.go#integrations/http-api/6]{meta='title="admin/products.go"'}

`Representation` answers each record with what its function builds. The OpenAPI document describes the type's JSON Schema, and a field that the user may not see is taken out by its JSON name. A list builds one value for each row, 50 to a page.

`Input` takes `PriceUpdate` for a write, refuses a member that it doesn't declare, and fills the form's values through `form.FormData`. The form's rules still validate those values, and a value that the write doesn't take answers `422`, so an input can't reach a field that the access leaves out.

## Serve a panel without pages

A service of its own returns a panel at `/integrations`, which serves the orders and the products to scripts:

::include[../../../go/examples/shop/docs/integrations/http-api/admin/integrations.go#integrations/http-api/7]{meta='title="admin/integrations.go"'}

`WithoutUI` leaves out the login, the assets, the root view and Inertia. The resources keep their policies and scopes, and `Representation` and `Input` give the script its data. The panel serves the API, the MCP server or both, and its `Register` refuses anything that only a browser opens:

```text
halogen: the integrations panel: it has no UI, so no renderer draws it: drop Renderer, or drop WithoutUI
```

A page, a dashboard, a widget, navigation, user menu items, a password reset, a sign-up, social login, a second factor and `Search` fail the same way.

## Tenants and nested resources

In a [panel with tenants](../tenancy/index.md), the API at `/admin/{tenant}/api` checks the user's membership, and another tenant's record answers `404`.

A [nested resource](../resources/nested-resources.md) answers under `{panel}/api/{parent}/{parent_key}/{resource}`, after its parent's scope and `View`. A child of another parent answers `404`.

## Limits and origin

A token makes 120 calls a minute, and a user as many across their tokens. Of those, 30 may write or run an action. `api.New().RateLimit(rate.PerMinute(300))` and `WriteRateLimit` change each, and a call past either answers `429` with `Retry-After`.

A script's writes dispatch the panel's own [write events](../reference/events.md#write-events), and a refusal of the panel's access rule or a policy dispatches `AuthorizationDenied`. Both carry the token's user as `Actor` and an `Origin` whose `Kind` is `schema.ActivityOriginKindAPI`, with the token's name as `Client` and its ID as `Token`. The [activity log](../resources/activity-log.md#understand-recorded-events) shows such a write as “Olivia Martin via the API”.

`api.New().Search()` serves `GET /admin/api/search?search=` over the resources that the token may read. It leaves out a resource with `WithoutFields`, whose match would tell the hidden value. `api.New().Action[A]()` serves a page's header action at `POST /admin/api/actions/{name}`.

## Export the API description

`GET {panel}/api/openapi.json` answers the [OpenAPI 3.1 document](../../shared/http-api.md#openapi): the operations that the resources open, their parameters, the records' and inputs' schemas, the bearer scheme and the problems. `halogen:openapi` writes the same document from the booted application, for a client generator or CI:

```shell
laravel halogen:openapi --panel admin --output openapi.json
```

Without `--output` it prints the document, and `--panel` is needed only when several panels serve an API.

## Test the API

`halogentest.NewAPI` creates a staff member's token on its first request, here with the `read` scope alone, and reads an order through the panel above:

::include[../../../go/examples/shop/docs/integrations/http-api/tests/api_test.go#integrations/http-api/9]{meta='title="tests/api_test.go"'}

[Test the HTTP API](../testing/http-api.md) covers refused input, stale tags and queued actions.

## See also

- Reference: [HTTP API requests and responses](../../shared/http-api.md)
- How-to: [Give clients scoped access](access.md)
- Testing: [Test the HTTP API](../testing/http-api.md)
- How-to: [Connect clients with OAuth](oauth.md)
