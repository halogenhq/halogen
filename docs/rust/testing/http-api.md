---
title: Test the HTTP API
description: Test a script's token scopes, version checks, validation errors, action outcomes and queued runs against a seeded panel.
type: how-to
related:
  - integrations/http-api
  - testing/actions
  - testing/mcp
  - getting-started/how-it-works
prerequisites:
  - testing/set-up
---

Check that the warehouse can edit the order it read and can't overwrite a later change. [Set up the tests](set-up.md) and [open each operation](../../integrations/http-api.md#open-a-resources-operations) in the resource's `api`. The test client uses the same grants and version checks as a script.

## Call the HTTP API

Shop's `with_api` serves [the example panel](../../integrations/http-api.md#enable-the-api) on the seeded database. If the application's panel already serves the API, import its resource and use `#[laravel::test]` without the panel override.

`app.halogen().api(&staff)` acts as the staff member. The first request creates a personal access token with `Scope::Read` across all resources. Each request sends that token as a bearer credential. Set `scopes` before the first request to grant both `Scope::Read` and `Scope::Write` for the correction.

::include[../../../rust/examples/shop/docs/testing/tests/samples/http_api.rs#testing/http-api/1]{meta='title="tests/api.rs"'}

The test creates order 87263, reads it by its route key and sends its `ETag` back in `If-Match`. Reading the stored order by primary key checks that the patch changed the intended row.

Select `tenant(&store)` before `api(&staff)` to call `{panel}/{tenant}/api` on a panel with tenant paths. Narrow the token with `only::<OrderResource>()` or `only_tenants([&store])`. Repeat `only::<R>()` to grant several resources. Use `token(text)` to send a token the test created.

| Client method                               | Request                                                                  |
| ------------------------------------------- | ------------------------------------------------------------------------ |
| `index::<R>()`, `get::<R>(key)`             | List records or read one by route key                                    |
| `post::<R>(body)`                           | Create a record                                                          |
| `patch::<R>(key, body)`, `delete::<R>(key)` | Change or delete a record                                                |
| `action::<A>(body)`                         | Run a resource, page or panel action                                     |
| `search(text)`, `openapi()`                 | Search or read the OpenAPI document                                      |
| `run(location)`                             | Read a queued run at its absolute URL                                    |
| `request(method, path)`                     | Call a path under the API root, including a query string or nested route |

Set `header` or `json` before awaiting the request. Use `assert_ok`, `header` and `json` on Laravel's `TestResponse`. With `contract-checks`, the client validates `200` bodies from `index`, `search`, `action` and `run`, plus `202` bodies, against the contract.

## Assert preconditions and problems

In a separate test, repeat the setup through the first read. Replace the patch with these requests. Omit the tag, send an empty country, make a valid change and reuse the first tag.

::include[../../../rust/examples/shop/docs/testing/tests/samples/http_api.rs#testing/http-api/2]{meta='title="tests/api.rs"'}

Only the valid patch changes the version. The last request gets the stored notes, **Leave at the door**, in the conflict's `record`.

Import `AssertsApi` through `halogen::testing::prelude`. Its problem assertions check the status and the `application/problem+json` content type. With `contract-checks`, they also validate the body against `Problem`.

| Assertion                         | Expected response                                           |
| --------------------------------- | ----------------------------------------------------------- |
| `assert_problem(status, pointer)` | A problem with that status and an error at the JSON Pointer |
| `assert_problem_status(status)`   | A problem with that status, regardless of its errors        |
| `assert_precondition_required()`  | A `428` problem for a missing `If-Match`                    |
| `assert_precondition_failed()`    | A `412` problem with a `record` object and an `ETag` header |
| `assert_accepted()`               | A `202` with `/api/runs/` in `Location`                     |

Use `assert_problem_status(422)` for an invalid query parameter. Check the parameter in the error's `detail`. A query has no pointer into the body. For a stale bulk selection, use `assert_problem_status(412)` because the conflict has no single record.

## Assert an action's outcomes

Open `MarkSelectedAsShipped` on the orders. Keep the first test's imports and `with_api` helper. Create two processing orders and search by their shared prefix to isolate them from the seed. Exclude 87270 and check that only 87271 ships.

::include[../../../rust/examples/shop/docs/testing/tests/samples/http_api.rs#testing/http-api/3]{meta='title="tests/api.rs"'}

The read token gets `403`. Check for `insufficient_scope` in `WWW-Authenticate`. The token with `Scope::Actions` gets one outcome. Verify its key and `succeeded` status, then check both orders in storage.

Try an unsupported filter in the selection too. Expect `422` at `/selection/filters/{name}`. For example, the orders use a tab for status, so a `status` filter fails at `/selection/filters/status`.

`action::<A>` looks up `A::NAME` among the resource actions, bulk actions and the panel's exposed actions. It panics if the name appears nowhere or in several places. Use `request` with the explicit path to test an ambiguous or closed route.

## Follow a queued run

Install `queue::fake()` before calling a [queued action](actions.md#test-a-queued-action). Call `assert_accepted()` on the response and compare the body's `run` with `Location`. Pass that URL to `api.run(location).await`. Expect `queued` and an absent `records` member while the jobs wait. Another user must get `404` at the same URL.

Get the jobs and completion callback from `queue.queued_run::<R, DatabaseNotification, _>()` with the resource and the panel's notification model. Run each job with `app.job(job).await.assert_succeeded()`. Finish with `app.callback(finished).finally().await?`. Read the run again and check `finished`, progress of 100 and each outcome in `records`.

## Denied and unreachable records

Use `assert_problem_status(404)` for a closed resource or operation, a record outside the user's scope and another tenant's record. For a policy denial, grant the required token scope and expect `403`. This isolates the policy check from the scope check.

Read an order as an admin. Check that `without_fields` removes `user_id` from the JSON object. A `null` value would still leave the key present. Try a sort, filter and group on the excluded field and expect `422` for each.

## Helpers

Use the [API client](#call-the-http-api) for requests and [`AssertsApi`](#assert-preconditions-and-problems) for problems and queued responses. To test expiry or revocation, [create a token](mcp.md#create-an-access-token) and pass its text to `token`. For more request options, call `build().await?` to get Laravel's `TestRequest` before sending it.

## See also

- [HTTP API requests and responses](../../integrations/http-api.md#requests-and-responses) lists response bodies and status codes.
- [Test actions](actions.md) covers queue and batch assertions.
- [The test kit reference](reference.md) lists panel requests and assertions.
- [The life of a write](../../getting-started/how-it-works.md#writes) explains the checks behind a save.
