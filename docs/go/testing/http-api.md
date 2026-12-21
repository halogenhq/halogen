---
title: Test the HTTP API
description: Call the panel's HTTP API as a user's script in a Go test, and assert its problems, version preconditions, action outcomes and queued runs.
type: how-to
related:
  - integrations/http-api
  - testing/actions
  - testing/mcp
  - getting-started/how-it-works
prerequisites:
  - testing/set-up
---

Call the [HTTP API](../../integrations/http-api.md) in a test with the grants and the version checks that a script has. [Set up your tests](set-up.md), and [open each operation](../../integrations/http-api.md#open-a-resources-operations) that the test calls in its resource's `API` function.

## Call the HTTP API

`halogentest.NewAPI(t, client, "admin", "/admin/api", &staff)` returns a client of the API at that root, which acts as the staff member. Its first request creates a personal access token for them, with the `read` scope over every resource, and each request sends it as a bearer credential. `Scopes` sets the token's scopes before that first request. Here the staff member also needs `ai.ScopeWrite` to change the notes.

The test makes an order with a number of its own, reads it and sends its `ETag` back in `If-Match`. After the patch, it reads the stored order by its ID:

::include[../../../go/examples/shop/docs/testing/http-api/tests/api_test.go#testing/http-api/1]{meta='title="tests/api_test.go"'}

`withAPI` serves the panel of [Serve an HTTP API](../../integrations/http-api.md#enable-the-api) in place of Shop's. In a panel with tenants, the root names the tenant, as `/admin/north-shop/api`. `Only("orders")` narrows the token to some resources, `OnlyTenants(&northShop)` limits it to some tenants, and `Token(text)` sends a token that the test made itself. `WithHeader` returns a copy of the client that sends a header with each request and shares its token.

| Method | Request |
|---|---|
| `Index(resource)`, `Get(resource, key)` | Read a list or a record |
| `Post(resource, body)` | Create a record |
| `Patch(resource, key, body)`, `Delete(resource, key)` | Change or delete a record |
| `Action[A](body)` | Run `A` on the resource that opens it, or as the panel's own |
| `Search(text)`, `OpenAPI()` | Search, or read the OpenAPI document |
| `Run(location)` | Read a queued run |
| `Request(method, path, body)` | Send a path under the API, with its query string or a nested record |

Each returns the framework's `*webtest.Response`, so `AssertOK`, `Header` and `JSON[T]` read it. `Index`, `Action`, `Search` and `Run` also fail the test when a `200` or a `202` breaks the contract.

## Assert preconditions and problems

Start from a fresh read, and use this sequence in place of the patch above. It leaves out the tag, sends an empty country, makes a valid change and sends the first tag again:

::include[../../../go/examples/shop/docs/testing/http-api/tests/problems_test.go#testing/http-api/2]{meta='title="tests/problems_test.go"'}

Only the valid change moves the version, so the last write finds **Leave at the door** in storage. Each problem assertion checks the status, the `application/problem+json` type and the body against the contract's `Problem`.

| Assertion | Expected response |
|---|---|
| `AssertProblem(t, response, status, pointer)` | The status, and an error at the JSON Pointer |
| `AssertProblemStatus(t, response, status)` | The status as a problem, whatever its errors |
| `AssertPreconditionRequired(t, response)` | `428` for a write without `If-Match` |
| `AssertPreconditionFailed(t, response)` | `412` with the stored `record` and its `ETag` |
| `AssertRunQueued(t, response)` | `202` with a `Location` under `/api/runs/` |

## Assert an action's outcomes

Open `MarkSelectedAsShipped` on the orders and give the token `ai.ScopeActions`. The script selects the processing orders that its search finds, all but `87270`, and the test reads the outcome of each record that ran:

::include[../../../go/examples/shop/docs/testing/http-api/tests/problems_test.go#testing/http-api/3]{meta='title="tests/problems_test.go"'}

`Action[A]` finds the action's path from its type: the resource whose API access opens `A`, or the panel's own actions. It fails the test when neither opens `A`, or when more than one resource does.

Check the order that the selection left out too. A filter that the list doesn't offer answers `422` at `/selection/filters/{name}`, and a token without the actions scope gets a `403` with `insufficient_scope` in `WWW-Authenticate`.

## Follow a queued run

Start the client with `laraveltest.Queue("database")`, so the run's jobs wait in the database queue until a worker takes them. `AssertRunQueued` checks the `202`, and `Run` reads its `Location`: the run's status is `queued`, and it has no `records` yet.

`client.Command("queue:work --stop-when-empty")` runs the jobs as a worker does. Read the run again for `finished` and each record's outcome in `records`. Another user gets a `404` at the same URL.

## Denied and unreachable records

Expect a `404` for a resource or an operation that the access doesn't open, for a record outside the user's scope and for another tenant's. A policy's denial answers `403`.

Check that `WithoutFields` leaves its field out even for an admin, and that a sort, a filter or a group on it answers `422`.

## Helpers

`NewAPI` is the [client](#call-the-http-api), and the [problem assertions](#assert-preconditions-and-problems) read its answers. To test a token's expiry or its revocation, create it with `halogentest.CreateAccessToken`, as [Give clients scoped access](../../integrations/access.md#let-users-create-tokens) shows, and send it with `Token`. The [test kit's reference](reference.md) and the package's [documentation](https://pkg.go.dev/halogenhq.dev/halogen/halogentest) list every helper.

## See also

- How-to: [Serve an HTTP API](../../integrations/http-api.md)
- Reference: [HTTP API requests and responses](../../integrations/http-api.md#requests-and-responses)
- Testing: [Test the MCP server](mcp.md)
- Testing: [Test actions](actions.md)
- Explanation: [The life of a write](../../getting-started/how-it-works.md#writes)
