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

Exercise the [HTTP API](../integrations/http-api.md) with the same grants and version checks as a script. [Set up your test application](set-up.md) and expose each operation you intend to call.

## Call the HTTP API

`app.halogen().api(&user)` creates a personal access token on the first request and sends it as a bearer token. It starts with read access. Here the staff member also needs `Scope::Write` to change the notes.

Choose an unused order number for the fixture. Read the order by that number and copy its `ETag` into `If-Match`. After the patch, fetch the order by primary key to check the stored notes.

::include[../../../rust/examples/shop/samples/roadmap/testing/http-api.rs#testing/http-api/1]{meta='title="tests/api.rs"'}

Use `tenant(&team)` before `api(&user)` to select `{panel}/{tenant}/api`. Restrict resources with `only::<R>()` and tenants with `only_tenants([&team])`, or supply a token with `token`. Add headers or JSON before awaiting a request.

| Method | Request |
|---|---|
| `index::<R>()`, `get::<R>(key)` | Read a list or one record |
| `post::<R>(body)` | Create a record |
| `patch::<R>(key, body)`, `delete::<R>(key)` | Change or delete a record |
| `action::<A>(body)` | Run the action on the resource that exposes it or at the panel level |
| `search(text)`, `openapi()` | Search or fetch the OpenAPI document |
| `run(location)` | Read a queued run |
| `request(method, path)` | Supply a path under the API, including query parameters or a nested record |

## Assert preconditions and problems

Start with a fresh read. Use this sequence in place of the successful patch above. Omit the tag, try an invalid country, make a valid change and reuse the original tag.

::include[../../../rust/examples/shop/samples/roadmap/testing/http-api.rs#testing/http-api/2]{meta='title="tests/api.rs"'}

Only the valid change advances the version. Check that the final request leaves **Leave at the door** in storage. With `contract-checks`, the `AssertsApi` assertions validate the response against `Problem` for errors.

| Assertion | Expected response |
|---|---|
| `assert_problem(status, pointer)` | The given status and an error at the JSON Pointer |
| `assert_problem_status(status)` | The given problem status regardless of field |
| `assert_precondition_required()` | `428` for a missing precondition |
| `assert_precondition_failed()` | `412` with the stored `record` and its `ETag` |
| `assert_accepted()` | `202` with a `Location` under `/api/runs/` |

## Assert an action's outcomes

Expose `MarkSelectedAsShipped`, import it from `app::admin::actions` and give the client the actions scope. Select all processing orders except `10270`. The test checks the first outcome in `records`.

::include[../../../rust/examples/shop/samples/roadmap/testing/http-api.rs#testing/http-api/3]{meta='title="tests/api.rs"'}

Check the remaining keys too when exclusions matter. An unsupported filter gives `422` at `/selection/filters/{name}`. A missing actions scope gives `403` with `insufficient_scope` in `WWW-Authenticate`.

## Follow a queued run

Install `queue::fake()` before dispatch. Use `assert_accepted()` and pass the response's `Location` to `run`. Expect `queued`. Retrieve the batch with `queue.queued_run::<R, DatabaseNotification, _>()`, over the panel's notification model, and [run its jobs](actions.md#test-a-queued-action) with `app.job`. Finish with `app.callback(finished).finally()`.

Read the run again. Check `finished` and the outcomes in `records`. A different user gets `404` at that URL.

## Denied and unreachable records

Expect `404` for an unexposed resource or operation, a record outside the query scope or one in another tenant. A policy denial gives `403`.

Check that `without_fields` omits a field even for an admin. Sorting, filtering or grouping by that field should return `422`.

## Helpers

The [test kit](reference.md) supplies the [API client](#call-the-http-api) and [response assertions](#assert-preconditions-and-problems). To control token expiry or revocation, [create the token separately](mcp.md#create-an-access-token).

## See also

- **How-to** [Serve an HTTP API](../integrations/http-api.md)
- **Reference** [HTTP API requests and responses](../../shared/http-api.md)
- **Testing** [Test the MCP server](mcp.md)
- **Testing** [Test actions](actions.md)
