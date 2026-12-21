---
title: Serve an HTTP API
description: Open chosen resource operations of a Go panel to scripts as JSON over HTTP, with personal access or OAuth tokens, ETag preconditions and OpenAPI.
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

Shop's warehouse runs a script that lists pending orders, ships a selection and corrects delivery notes. The script sends a staff member's [personal access token](access.md), or a token that a staff member granted it through [OAuth](oauth.md), and acts as that user. A call runs when the resource opens the operation, the token's scopes cover it and the user's policy allows it. [HTTP API requests and responses](../../shared/http-api.md) holds the wire format.

## Enable the API

Give the panel its token store and pass `api.New()` to `API`. This panel keeps the team's pages and serves the API beside them:

::include[../../../go/examples/shop/docs/integrations/http-api/admin/panel.go#integrations/http-api/1]{meta='title="admin/panel.go"'}

The API answers at `/admin/api`, outside the panel's session, CSRF check and Inertia. Each network, an IPv4 address or an IPv6 `/64`, may send 600 calls a minute, with bodies of up to 4 MB. An unknown path below the API answers a `404` problem, never the login page.

The API takes the personal access tokens that staff create on [the account page](access.md#let-users-create-tokens). With the panel's OAuth server, it also takes the tokens issued for the API's own URL, but none of the MCP server's, since each server keeps [a consent of its own](oauth.md#keep-a-consent-per-server). A panel that takes neither kind of token fails `Register`:

```text
halogen: the admin panel: its API accepts no credential: keep personal access tokens with AccessTokens(ai.NewAccessTokens("halogen_access_tokens")), or let clients ask for access with OAuth(ai.NewOAuthServer("halogen_oauth"))
```

A call without a working token answers `401`. Its `WWW-Authenticate` challenge names the API's metadata, at `/.well-known/oauth-protected-resource/admin/api`, and adds `error="invalid_token"` for a token that the API doesn't take.

## Open a resource's operations

A resource opens nothing until its `API` function returns an access. A [store resource](../../resources/record-stores.md) has the same setter. The orders open their reads, their updates, both shipping actions and the items' manager:

::include[../../../go/examples/shop/docs/integrations/http-api/admin/orders.go#integrations/http-api/3]{meta='title="admin/orders.go"'}

Scripts read and update the orders and run both shipping actions. None of them learns who on the team took an order, since `WithoutFields(&o.UserID)` keeps that column out. `Update` opens the fields that the user may write on the edit page. [Declare an input](#shape-what-scripts-read-and-write) to take fewer.

| Setter | Effect |
|---|---|
| `api.NewAccess()` | Opens nothing, as a resource without `API` does |
| `api.NewReadAccess()` | Opens the list and the record |
| `Create`, `Update`, `Delete` | Open `POST`, `PATCH` and `DELETE`, each alone |
| `Action[A]`, `BulkAction[A]` | Open the action at `/actions/{name}` |
| `RelationManager(&o.Items)` | Opens the manager's links |
| `WithoutFields(&o.UserID)` | Keeps columns out of every answer and every query, whoever asks |
| `Representation`, `Input` | Replace the shape of a record and of a write |
| `Description(text)` | Describes the resource in the OpenAPI document |

What AI clients reach is declared apart, with [`AI`](resource-access.md), so opening one interface opens nothing in the other. An operation that the access doesn't open answers `404`. `Register` refuses an access that opens an action, a bulk action, a delete or a relation manager that the resource doesn't have. It also refuses an open resource whose slug is `actions`, `runs` or `search`, the API's own paths.

A token needs `read` to read, `write` to create, update and link, `delete` to delete and `actions` to run an action. A missing scope answers `403` with a challenge that says `error="insufficient_scope"` and names the scope. The user's policy then decides on each record.

## Read lists and records

`GET /admin/api/orders?read=pending` reads Shop's **Pending** tab. A list takes `search`, `sort=-total`, `filter[name]`, `group` and `summaries=true`, with `page` or `cursor`. A script starts without the list's default tab, group and filters. `per_page` takes the largest of the table's page sizes that fits the request, 50 at most. A filter, sort, group, tab or lens that the list doesn't offer answers `422`, naming the parameter, and so does a search of a list that has none.

Each item of `data` holds the table's columns. A grouped list adds `groups`, and `summaries=true` adds `summaries`.

`GET /admin/api/orders/10263` answers the View page's fields. Its `ETag` holds the order's key and the version that its edit page carries: keep it as it comes, quotes included. Sent back in `If-None-Match`, it answers `304` while the order hasn't changed. A key outside the user's scope answers `404`, and a denied `View` a `403`. The policy alone decides, so a resource with `WithoutViewPage` still answers its records.

A record leaves out what the panel hides from the user: a field that the form, the table or the View page hides, and an entry whose `VisibleFor` or `VisibleFunc` refuses the record. `WithoutFields` also closes the ways around a kept-out column:

- A foreign key takes its relationship along. Without `&o.UserID`, no script reads that person's name, or searches, filters, sorts or groups by it.
- A function of the resource may read any column, so computed columns and entries leave the answers. A record's values come as its model serializes them.
- A run's outcomes carry no title, and the API's search passes over the resource.

`api.New().Search()` serves `GET /admin/api/search?search=`, the global search over the resources that the token and the user may read, 60 times a minute for each user.

## Write with the record's version

To correct an order's notes, send that field alone, with the tag from the read in `If-Match`:

```shell
curl -X PATCH https://shop.example.com/admin/api/orders/10263 \
  -H "Authorization: Bearer $SHOP_API_TOKEN" \
  -H 'If-Match: "WyIxMDI2MyIsM10"' \
  -H "Content-Type: application/json" \
  -d '{"notes": "Leave at the door"}'
```

The write checks the `Update` ability, validates with the form's rules, and runs the resource's hooks and [write events](../concepts/writes.md) in its transaction. The answer carries the record and its tag for the next edit. A save that moves the record out of what the user may read answers `204`.

- Without `If-Match`, the call answers `428`. With a stale tag it answers `412` with the current `record` and its `ETag`.
- `If-Match: *` writes over any version. A resource with `WithoutVersionCheck` sends no tag and asks for none.
- A value that fails a rule, or a field that the write doesn't take, answers `422` with pointers such as `/shipping_country`.

With `Create`, a `POST` to the list answers `201` with the record's URL in `Location`, and the record itself when the user may read it. A form that requires an upload, or a field that `WithoutFields` keeps out, refuses the create with a `422`. With `Delete`, a `DELETE` takes the same preconditions, goes through the resource's **Delete** and answers `204`. A soft-deleting resource moves the record to the trash.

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
| Bulk | `keys`, or `all` with the list's `filters`, `search` and `read`, less the keys of `except`, up to the table's `MaxSelectableRecords`, or 100,000 records for a queued action |
| Of one record | One key in `keys` |
| Of the resource | None |

Each record is authorized, the input is validated and the action's rate limit applies. The answer holds the action's data and one outcome a record: `succeeded`, `rejected`, `failed` or `notAttempted`. A validation error points under `/input` or `/selection`.

A [versioned action](../../resources/lifecycle-hooks.md#stale-saves) needs `If-Match`, with one tag for each key in bulk. `RequiresConfirmation` asks the panel's users alone, since the call is the confirmation. An action with `RequiresPasswordConfirmation` answers `423`, and one that answers with a file `406`, before either runs.

## Follow a queued run

A [queued action](../actions/queued-actions.md) answers `202` with its run's URL in `Location`. `GET /admin/api/runs/{id}` answers the run's action, progress and status: `queued`, `finished` or `cancelled`. A run that ended lists each record's outcome in `records`.

The run answers its own user, in the panel and tenant where it started, for a day. Anyone else gets a `404`.

## Link related records

`RelationManager` opens what the [relation manager](../../resources/relation-managers.md) itself offers: attach or associate, and detach or dissociate. Shop's items manager has none of them, so it answers `403` until you add one.

`POST /admin/api/orders/10263/relationships/items` then links the records in `keys`. It binds the manager as the order's edit page does, checks each related record's policy, and answers `204`. A record that the manager can't link answers `422` at `/keys`. An attach with a [`JoinRowForm`](../../resources/relation-managers.md#show-the-join-rows-columns) takes the join row's values in `input`, with errors at pointers such as `/input/lead_time_days`, and any other link refuses a member of `input`. `DELETE` with `keys` unlinks the records and answers each one's outcome.

## Shape what scripts read and write

A marketplace's feed needs a shape that outlives changes to the table and the View page. `ProductFeedItem` and `PriceUpdate` are structs of their own, beside the resource:

::include[../../../go/examples/shop/docs/integrations/http-api/admin/products.go#integrations/http-api/6]{meta='title="admin/products.go"'}

`Representation` answers each record with what its function builds, and the OpenAPI document describes a record by the struct's JSON Schema. A list leaves out a record that the user may list but not view. A representation also loses, by its JSON name, a field that the user may not see.

`Input` takes `PriceUpdate` for a write and refuses a member that the struct doesn't declare. Its function fills the form through `form.FormData`, and the form's rules validate what it sets. `Register` refuses a `Representation` or an `Input` over another model than the resource's. Neither function widens what the user's policies and the access allow.

## Serve a resource without pages

The marketing platform issues Shop's coupons through the API, and nobody edits one in the panel. A resource that sets neither `Form` nor `Table` has no pages: its URLs in the panel answer `404`, and the sidebar, the global search and the create menu leave it out. The resource's own `Representation` builds what its records read as, in the API, the MCP server and the [application's own code](../reference/server-api.md#records-for-one-user), and its `Input` takes the whole of a write:

::include[../../../go/examples/shop/docs/integrations/http-api/admin/coupons.go#integrations/http-api/10]{meta='title="admin/coupons.go"'}

A write decodes the body into `IssuedCoupon`, refusing a member that the struct doesn't declare, and checks it with its `Rules` method and the resource's `RulesFunc` of each member's column, as [Laravel checks a struct](https://laravel.com/go/docs/0.x/validation#validating-data-without-a-request) outside a request. The policy and the hooks run next, and `Input`'s function copies the input into the record. An update takes the whole input, and the OpenAPI document requires its members on a `PATCH` too. A write's event carries the changes of the representation's fields, which hold nothing that a client may not read.

Without `Input`, the resource writes nothing, and `Register` refuses an access that opens a create or an update. It also refuses an access's own `Input`, which fills a form that the resource doesn't have, a `Representation` beside a `Table`, and a setter that builds or words a page:

```text
halogen: the admin panel's coupons resource: it has no pages, so nothing for its Infolist to build or word: remove it
```

## Serve a panel without pages

A service of its own returns a panel at `/integrations`, which serves the orders and the products to scripts at `/integrations/api`:

::include[../../../go/examples/shop/docs/integrations/http-api/admin/integrations.go#integrations/http-api/7]{meta='title="admin/integrations.go"'}

`WithoutUI` leaves out the login, the assets, the root view and Inertia. Policies and scopes stay. Such a panel serves the API, the MCP server or both. `Register` refuses a renderer, a page, a widget, a navigation, user menu items, the account pages that only a browser opens, and `Search`, whose results lead to pages:

```text
halogen: the integrations panel: it has no UI, so no renderer draws it: drop Renderer, or drop WithoutUI
```

## Run an action on no record

`api.New().Action[A]()` opens an action of the panel at `POST /admin/api/actions/{name}`, under that action's own `Authorize` and the `actions` scope:

- A page's header action, which also asks who may open the page.
- An [`action.Panel`](../actions/reference.md#the-traits), which runs for the user on no record and no page. Add it with the panel's `Actions(action.NewPanelAction(..))`, the one kind of action that a panel without pages can have.

`Register` refuses an action that the API opens unless exactly one page, or the panel, has it. It also refuses an action that the panel adds and none of the API, the MCP server and the [assistant](assistant.md) opens.

## Tenants and nested resources

A [panel with tenants](../../users-and-access/tenancy.md) serves the API under each tenant, at `/admin/{tenant}/api`, or at `/admin/api` on the tenant's own host. It checks the user's membership, and another tenant's record answers `404`. A token that its user [limited to some tenants](access.md#limit-a-token-to-some-tenants) gets a `404` from the others.

A [nested resource](../../resources/relation-managers.md#nested-resources) answers at `/admin/api/{parent}/{parent_key}/{resource}`, after its parent's scope and `View`. A child of another parent answers `404`.

## Limits and origin

A user makes 120 calls a minute across their tokens, of which 30 may write or run an action. `api.New().RateLimit(rate.PerMinute(300))` and `WriteRateLimit` change each, and a call past either answers `429` with `Retry-After`.

A script's writes dispatch the panel's [write events](../reference/events.md#write-events), and a policy's refusal dispatches `AuthorizationDenied`. Both name the token's user as `Actor`. Their `Origin` has the `Kind` `schema.ActivityOriginKindAPI`, the token's name or the OAuth client's as `Client`, and the token's ID as `Token`. The [activity log](../../resources/activity-log.md#understand-recorded-events) shows such a write as “Olivia Martin via the API”.

## Export the API description

`GET /admin/api/openapi.json` answers the [OpenAPI 3.1 document](../../shared/http-api.md#openapi) of every open operation. `halogen:openapi` writes the same document from the booted application, for a client generator or CI:

```shell
laravel halogen:openapi --panel admin --output openapi.json
```

It prints the document without `--output`, and needs `--panel` when several panels serve an API.

The document gives a list's rows and a record the Go types of the columns that they show. Where the model's own `MarshalJSON` writes a column in another form, give the resource a [representation](#shape-what-scripts-read-and-write), whose schema is its own.

## Test the API

`halogentest.NewAPI` is a client whose first request creates a personal access token for the staff member, with `read` over every resource unless `Scopes` and `Only` say otherwise. This one reads an order through the panel above:

::include[../../../go/examples/shop/docs/integrations/http-api/tests/api_test.go#integrations/http-api/9]{meta='title="tests/api_test.go"'}

The client fails the test when a page of records, an action result, a run or a problem breaks the wire contract. [Test the HTTP API](../testing/http-api.md) covers refused input, stale tags and queued actions.

## See also

- Reference: [HTTP API requests and responses](../../shared/http-api.md)
- How-to: [Give clients scoped access](access.md)
- Testing: [Test the HTTP API](../testing/http-api.md)
- Explanation: [One panel, three interfaces](../concepts/three-doors.md)
- How-to: [Serve an MCP server](mcp-server.md)
