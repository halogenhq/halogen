---
title: Serve an HTTP API
description: Open chosen resource operations to scripts as JSON over HTTP in Go, with personal access or OAuth tokens, ETag preconditions, problem details and an OpenAPI document.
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

Shop's warehouse runs a script that lists pending orders, ships a selection and corrects delivery notes. It sends a staff member's [personal access token](access.md), or a token that a staff member let it have through [OAuth](oauth.md), and an operation runs when the resource opens it and the user's policy allows it. [HTTP API requests and responses](../../shared/http-api.md) holds the wire format.

## Enable the API

Give the panel its token store and pass `api.New()` to `API`. This panel keeps the team's pages and serves the API over the orders and the customers:

::include[../../../go/examples/shop/docs/integrations/http-api/admin/panel.go#integrations/http-api/1]{meta='title="admin/panel.go"'}

The orders answer at `/admin/api/orders`, and one order at `/admin/api/orders/{number}`. In a panel with tenants the API is at `{panel}/{tenant}/api`. An unknown path under it answers a `404` problem, never the login page.

The API's routes run outside the panel's session, CSRF and Inertia middleware. One address may send 600 calls a minute, with bodies of up to 4 MB. The API takes the personal access tokens that staff create on [the account page](access.md#let-users-create-tokens). With the panel's [OAuth server](oauth.md), it also takes the tokens issued for its own URL, and none of those for the [MCP server](mcp-server.md). With neither, `Register` returns an error:

```text
halogen: the admin panel: its API accepts no credential: keep personal access tokens with AccessTokens(ai.NewAccessTokens("halogen_access_tokens")), or let clients ask for access with OAuth(ai.NewOAuthServer("halogen_oauth"))
```

A call without a working token answers `401`. Its `WWW-Authenticate` challenge names the metadata at `/.well-known/oauth-protected-resource/admin/api`, which names the panel's authorization server when it has one, with `error="invalid_token"` for a token that the panel doesn't take.

## Open a resource's operations

A resource opens nothing until its `API` function returns an access. The orders open their reads, their updates, both shipping actions and the items' manager:

::include[../../../go/examples/shop/docs/integrations/http-api/admin/orders.go#integrations/http-api/3]{meta='title="admin/orders.go"'}

Scripts read the orders, correct them and ship them, and never learn who on the team took one, since `WithoutFields(&o.UserID)` keeps that column out. `Update` opens the fields that the user may write on the edit page. [Declare an input](#shape-what-scripts-read-and-write) to take fewer.

| Setter | Effect |
|---|---|
| `api.NewAccess()` | Opens nothing |
| `api.NewReadAccess()` | Opens the list and the record |
| `Create`, `Update`, `Delete` | Open `POST`, `PATCH` and `DELETE`, each alone |
| `Action[A]`, `BulkAction[A]` | Open the action at `/actions/{name}` |
| `RelationManager(&o.Items)` | Opens the manager's link and unlink |
| `WithoutFields(&o.UserID)` | Keeps the columns from every user's script |
| `Description(text)` | Describes the resource in the OpenAPI document |

What AI clients reach is declared apart, with [`AI`](mcp-server.md#choose-what-each-resource-opens), so opening one interface opens nothing in the other. The panel refuses to boot an access that opens an action, a delete or a relation manager that the resource doesn't run. It also refuses an open resource whose slug is `actions`, `runs` or `search`, the API's own paths.

A token needs `read` to read, `write` to create, update and link, `delete` to delete and `actions` to run an action. A missing scope answers `403` with `error="insufficient_scope"`. The user's policy then decides on each record.

## Read lists and records

`GET /admin/api/orders?read=processing` reads Shop's **Processing** tab. A list takes `search`, `sort=-total`, `filter[name]`, `group` and `summaries=true`, with `page` or `cursor` and one of the list's page sizes in `per_page`, 50 at most. A script starts without the list's default tab, group and filters. Naming a filter, sort, group or tab that the list doesn't offer answers `422`.

Each item of `data` holds the table's columns. A grouped list adds `groups`, and `summaries=true` adds the `summaries` of the columns that the table sums up.

`GET /admin/api/orders/10263` answers the View page's fields. Its `ETag` is the version that the edit page carries: keep it as it comes, quotes included. Sent back in `If-None-Match`, it answers `304` while the order hasn't changed. A key outside the user's scope answers `404`, and a denied `View` a `403`. The policy alone decides: a resource without a View page still answers its records.

`WithoutFields` also closes the ways around a kept-out column:

- A foreign key takes its relationship along. Without `&o.UserID`, no script reads that person's name, or searches, filters, sorts or groups by it.
- A function of the resource may read any column, so computed columns and entries leave the answers. A record's values come as its model serializes them.
- A run's outcomes carry no title, and the API's search passes over the resource.

## Write with the record's version

To correct an order's notes, send that field alone, with the tag from the read in `If-Match`:

```shell
curl -X PATCH https://shop.example.com/admin/api/orders/10263 \
  -H "Authorization: Bearer $SHOP_API_TOKEN" \
  -H 'If-Match: "WyIxMDI2MyIsM10"' \
  -H "Content-Type: application/json" \
  -d '{"notes": "Leave at the door"}'
```

The write is the edit page's: the `Update` ability, the form's rules, its hooks, its transaction and its [write events](../reference/events.md#write-events). The answer carries the tag for the next edit.

- Without `If-Match`, the call answers `428`. With a stale tag it answers `412` with the current `record` and its `ETag`.
- `If-Match: *` writes over any version. A resource with `WithoutVersionCheck` sends no tag and asks for none.
- A value that fails a rule, or a field that the write doesn't take, answers `422` with pointers such as `/shipping_country`.

With `Create`, a `POST` to the list answers `201` with the record's URL in `Location`, and the record itself when the user may read it. A resource whose required columns only the panel's pages fill refuses it. With `Delete`, a `DELETE` takes the same preconditions, runs the resource's Delete action and answers `204`. A soft-deleted record goes to the trash.

## Run actions

`POST /admin/api/orders/actions/{name}` takes a `selection` and an `input`. This call ships every processing order but 10270:

```shell
curl -X POST https://shop.example.com/admin/api/orders/actions/mark-selected-as-shipped \
  -H "Authorization: Bearer $SHOP_API_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"selection": {"all": true, "read": "processing", "except": ["10270"]}, "input": {}}'
```

| Action | `selection` |
|---|---|
| Bulk | `keys`, or `all` with the list's `filters`, `search` and `read`, less the keys of `except`, up to the table's `MaxSelectableRecords` |
| Of one record | One key in `keys` |
| Of the resource | None |

Each record is authorized, the input is validated and the action's rate limit applies. The answer holds the action's data and one outcome a record: `succeeded`, `rejected`, `failed` or `notAttempted`. A validation error points under `/input` or `/selection`.

A [versioned action](../resources/stale-saves.md#cover-other-edit-paths) needs `If-Match`, with one tag for each key in bulk. `RequiresConfirmation` asks the panel's users alone, since the call is the confirmation. An action that answers with a file is a `406`, and one with `RequiresPasswordConfirmation` a `423`, before either runs.

## Follow a queued run

A [queued action](../actions/queued-actions.md) answers `202` with its run's URL in `Location`. `GET {panel}/api/runs/{id}` answers the run's action, progress and status, `queued`, `finished` or `cancelled`. A run that ended lists each record's outcome in `records`.

The run answers its own user, in the panel and tenant where it started, for a day. Anyone else gets a `404`.

## Link related records

`RelationManager` opens what the [relation manager](../resources/relation-managers.md) itself offers. Shop's items manager has neither an associate nor a dissociate action, so it answers `403` until you add one.

`POST /admin/api/orders/10263/relationships/items` then links the records in `keys`, under the order's `Update` and the related policy, and answers `204`. A manager with a `JoinRowForm` takes the join row's values in `input` and validates them as its modal does, with pointers such as `/input/lead_time_days`. Any other link refuses a member of `input`. `DELETE` with `keys` unlinks the records and answers each one's outcome.

## Shape what scripts read and write

A marketplace's feed needs a shape that outlives changes to the table and the View page. `ProductFeedItem` and `PriceUpdate` are structs of their own, beside the resource:

::include[../../../go/examples/shop/docs/integrations/http-api/admin/products.go#integrations/http-api/6]{meta='title="admin/products.go"'}

`Representation` answers each record with what its function builds. The OpenAPI document holds the struct's JSON Schema, and a field that the user may not see is taken out by its JSON name. A list builds one value for each row, 50 to a page.

`Input` takes `PriceUpdate` for a write and refuses a member that it doesn't declare. Its function fills the form through `form.FormData`, whose rules validate the values. An input can't reach a field that the access leaves out.

## Serve a panel without pages

A service of its own returns a panel at `/integrations`, which serves the orders and the products to scripts:

::include[../../../go/examples/shop/docs/integrations/http-api/admin/integrations.go#integrations/http-api/7]{meta='title="admin/integrations.go"'}

`WithoutUI` leaves out the login, the assets, the root view and Inertia. Policies and scopes stay. Such a panel serves the API, the MCP server or both, and its `Register` refuses anything that only a browser opens:

```text
halogen: the integrations panel: it has no UI, so no renderer draws it: drop Renderer, or drop WithoutUI
```

A page, a dashboard, a widget, navigation, user menu items, a password reset, a sign-up, social login, a second factor and `Search` fail the same way.

## Run an action on no record

`api.New().Action[A]()` opens an action of the panel at `POST /admin/api/actions/{name}`, under that action's own `Authorize`:

- A page's header action, which also asks who may open the page.
- An [`action.Panel`](../actions/placing-actions.md), which runs for the user on no record and no page. Add it with the panel's `Actions(action.NewPanelAction(..))`, the one kind that a panel without pages can have.

`Register` refuses an action that the API opens and the panel lacks, and one that the panel adds and neither the API nor the MCP server opens.

## Tenants and nested resources

In a [panel with tenants](../tenancy/index.md), the API at `/admin/{tenant}/api` checks the user's membership, and another tenant's record answers `404`.

A [nested resource](../resources/nested-resources.md) answers under `{panel}/api/{parent}/{parent_key}/{resource}`, after its parent's scope and `View`. A child of another parent answers `404`.

## Limits and origin

A user makes 120 calls a minute across their tokens, of which 30 may write or run an action. `api.New().RateLimit(rate.PerMinute(300))` and `WriteRateLimit` change each, and a call past either answers `429` with `Retry-After`.

A script's writes dispatch the panel's own [write events](../reference/events.md#write-events), and a refusal dispatches `AuthorizationDenied`. Both name the token's user as `Actor`. Their `Origin` has the `Kind` `schema.ActivityOriginKindAPI`, the name of the personal access token or of the OAuth client as `Client`, and the credential's ID as `Token`. The [activity log](../resources/activity-log.md#understand-recorded-events) shows such a write as “Olivia Martin via the API”.

`api.New().Search()` serves `GET /admin/api/search?search=` over the resources that the token and the user may read.

## Export the API description

`GET {panel}/api/openapi.json` answers the [OpenAPI 3.1 document](../../shared/http-api.md#openapi) of every open operation. `halogen:openapi` writes the same document from the booted application, for a client generator or CI:

```shell
laravel halogen:openapi --panel admin --output openapi.json
```

It prints the document without `--output`, and needs `--panel` when several panels serve an API.

The document gives a list's rows and a record the Go types of the columns that they show. Where the model's own `MarshalJSON` writes a column in another form, give the resource a [representation](#shape-what-scripts-read-and-write), whose schema is its own.

## Test the API

`halogentest.NewAPI` creates a staff member's token on its first request, here with the `read` scope alone, and reads an order through the panel above:

::include[../../../go/examples/shop/docs/integrations/http-api/tests/api_test.go#integrations/http-api/9]{meta='title="tests/api_test.go"'}

It checks each page of records, action result and run against the wire contract. [Test the HTTP API](../testing/http-api.md) covers refused input, stale tags and queued actions.

## See also

- Reference: [HTTP API requests and responses](../../shared/http-api.md)
- How-to: [Give clients scoped access](access.md)
- Testing: [Test the HTTP API](../testing/http-api.md)
- How-to: [Serve an MCP server](mcp-server.md)
- Explanation: [One panel, three interfaces](../concepts/three-doors.md)
