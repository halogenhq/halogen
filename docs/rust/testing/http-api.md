---
title: Test the HTTP API
description: Call the panel's HTTP API as a user's script in a test, and assert its problems, version preconditions, action outcomes and queued runs.
type: how-to
related:
  - integrations/http-api
  - testing/mcp
  - testing/actions
  - concepts/writes
prerequisites:
  - testing/set-up
roadmap: [P59]
---

Call the [HTTP API](../integrations/http-api.md) in a test with the grants and the version checks that a script has. [Set up your tests](set-up.md), and [open each operation](../integrations/http-api.md#open-a-resources-operations) that the test calls in its resource's `api`.

## Call the HTTP API

`app.halogen().api(&staff)` returns a client of the API that acts as the staff member. Its first request creates a personal access token for them, with `Scope::Read` over every resource, and each request sends it as a bearer credential. `scopes` sets the token's scopes before that first request. Here the staff member also needs `Scope::Write` to change the notes.

The test makes an order with a number of its own, reads it and sends its `ETag` back in `If-Match`. After the patch, it reads the stored order by its ID:

::include[../../../rust/examples/shop/samples/roadmap/testing/http-api.rs#testing/http-api/1]{meta='title="tests/api.rs"'}

In a panel with tenants, `tenant(&team)` before `api(&user)` calls `{panel}/{tenant}/api`. `only::<R>()` narrows the token to some resources, `only_tenants([&team])` limits it to some tenants, and `token(text)` sends a token that the test made itself. A request takes `header` and `json` before you await it.

| Method | Request |
|---|---|
| `index::<R>()`, `get::<R>(key)` | Read a list or a record |
| `post::<R>(body)` | Create a record |
| `patch::<R>(key, body)`, `delete::<R>(key)` | Change or delete a record |
| `action::<A>(body)` | Run `A` on the resource that opens it, or as the panel's own |
| `search(text)`, `openapi()` | Search, or read the OpenAPI document |
| `run(location)` | Read a queued run |
| `request(method, path)` | Send a path under the API, with its query string or a nested record |

Each awaits to the framework's `TestResponse`, so `assert_ok`, `header` and `json` read it. With the `contract-checks` feature, a page of records, a search, an action's answer and a run are validated against the contract.

## Assert preconditions and problems

Start from a fresh read, and use this sequence in place of the patch above. It leaves out the tag, sends an empty country, makes a valid change and sends the first tag again:

::include[../../../rust/examples/shop/samples/roadmap/testing/http-api.rs#testing/http-api/2]{meta='title="tests/api.rs"'}

Only the valid change moves the version, so the last write finds **Leave at the door** in storage. The assertions come from `AssertsApi`. Each checks the status and the `application/problem+json` type, and with `contract-checks` the body against the contract's `Problem`.

| Assertion | Expected response |
|---|---|
| `assert_problem(status, pointer)` | The status, and an error at the JSON Pointer |
| `assert_problem_status(status)` | The status as a problem, whatever its errors |
| `assert_precondition_required()` | `428` for a write without `If-Match` |
| `assert_precondition_failed()` | `412` with the stored `record` and its `ETag` |
| `assert_accepted()` | `202` with a `Location` under `/api/runs/` |

## Assert an action's outcomes

Open `MarkSelectedAsShipped` on the orders, import it from `app::admin::actions` and give the token `Scope::Actions`. The script selects the processing orders, all but `10270`, and the test reads the outcome of the first record that ran:

::include[../../../rust/examples/shop/samples/roadmap/testing/http-api.rs#testing/http-api/3]{meta='title="tests/api.rs"'}

`action::<A>` finds the action's path from its type: the resource whose API access opens `A`, or the panel's own actions. It panics when neither opens `A`, or when more than one resource does.

Check the order that the selection left out too. A filter that the list doesn't offer answers `422` at `/selection/filters/{name}`, and a token without the actions scope gets a `403` with `insufficient_scope` in `WWW-Authenticate`.

## Follow a queued run

Install `queue::fake()` before the request that dispatches. `assert_accepted()` checks the `202`, and `run` reads its `Location`: the run's status is `queued`, and it has no `records` yet.

`queue.queued_run::<R, DatabaseNotification, _>()`, over the panel's notification model, gives the run's jobs and its finish. [Run each job](actions.md#test-a-queued-action) with `app.job`, then the finish with `app.callback(finished).finally()`. Read the run again for `finished` and each record's outcome in `records`. Another user gets a `404` at the same URL.

## Denied and unreachable records

Expect a `404` for a resource or an operation that the access doesn't open, for a record outside the user's scope and for another tenant's. A policy's denial answers `403`.

Check that `without_fields` leaves its field out even for an admin, and that a sort, a filter or a group on it answers `422`.

## Helpers

`api` is the [client](#call-the-http-api), and the [`AssertsApi` assertions](#assert-preconditions-and-problems) read its answers. To test a token's expiry or its revocation, [create the token](mcp.md#create-an-access-token) in the test and send it with `token`. The [test kit's reference](reference.md) lists every helper.

## See also

- How-to: [Serve an HTTP API](../integrations/http-api.md)
- Reference: [HTTP API requests and responses](../../shared/http-api.md)
- Testing: [Test the MCP server](mcp.md)
- Testing: [Test actions](actions.md)
- Explanation: [The life of a write](../concepts/writes.md)
