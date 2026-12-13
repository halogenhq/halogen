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

A test of the HTTP API calls it as a script would, with a personal access token of one of the panel's users, and asserts what the script reads: the records, the `ETag`, each problem's status and JSON Pointer, each record's outcome and the queued run. Declare the resources' [API access](../integrations/http-api.md) and [set up the tests](set-up.md) first.

## Call the HTTP API

`app.halogen().api(&user)` is a client over the panel's API. Its first request creates a personal access token of the user's, with `Scope::Read` unless `scopes` grants others, and every request sends it as `Authorization: Bearer`. Under a tenant, `app.halogen().tenant(&team).api(&user)` calls `{panel}/{tenant}/api`.

```rust,ignore {title="tests/api.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, User};
use halogen::ai::Scope;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn a_script_corrects_the_notes_of_the_order_it_read(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = create!(Order::factory() { number: "10263" }).await?;
    let api = app.halogen().api(&staff).scopes([Scope::Read, Scope::Write]);

    let read = api.get::<OrderResource>("10263").await;
    read.assert_ok();
    let etag = read.header("etag").expect("the order's version").to_owned();

    api.patch::<OrderResource>("10263", json!({ "notes": "Leave at the door" }))
        .header("if-match", &etag)
        .await
        .assert_ok();
    assert_eq!(
        Order::find_or_fail(order.id).await?.notes.as_deref(),
        Some("Leave at the door")
    );
    Ok(())
}
```

| Method | Calls |
|---|---|
| `index::<R>()` | `GET {api}/{resource}` |
| `get::<R>(key)` | `GET {api}/{resource}/{key}` |
| `post::<R>(body)` | `POST {api}/{resource}` |
| `patch::<R>(key, body)` | `PATCH {api}/{resource}/{key}` |
| `delete::<R>(key)` | `DELETE {api}/{resource}/{key}` |
| `action::<A>(body)` | `POST {api}/{resource}/actions/{action}` of the one resource that opens `A`, or a page's action at `{api}/actions/{action}` |
| `search(text)`, `openapi()` | The search and the OpenAPI document |
| `run(location)` | A queued run at the `Location` of its `202` |
| `request(method, path)` | Any path under the API, such as a list's query string or a nested resource's path under its parent record |

Each returns a request that `header(..)` and `json(..)` extend before it is awaited. `only::<R>()` narrows the token to some resources, and `token(..)` sends one that the test made, such as a revoked token.

## Assert preconditions and problems

Every error of the API is a problem, which the assertions of `AssertsApi` check, and with `contract-checks` they validate it against the contract's `Problem`:

```rust,ignore {title="tests/api.rs"}
api.patch::<OrderResource>("10263", json!({ "notes": "Leave at the door" }))
    .await
    .assert_precondition_required();

api.patch::<OrderResource>("10263", json!({ "shipping_country": "" }))
    .header("if-match", &etag)
    .await
    .assert_problem(422, "/shipping_country");

api.patch::<OrderResource>("10263", json!({ "notes": "Leave at the door" }))
    .header("if-match", &etag)
    .await
    .assert_ok();
api.patch::<OrderResource>("10263", json!({ "notes": "Call first" }))
    .header("if-match", &etag)
    .await
    .assert_precondition_failed();
```

| Assertion | Passes on |
|---|---|
| `assert_problem(status, pointer)` | A problem of `status` whose errors name the input at `pointer`, such as `/shipping_country` or an action's `/input/note` |
| `assert_problem_status(status)` | A problem of `status`, whatever its inputs |
| `assert_precondition_required()` | A `428` |
| `assert_precondition_failed()` | A `412` with the record as it is now in `record`, and its `ETag` |
| `assert_accepted()` | A `202` whose `Location` is a run under `/api/runs/` |

A failed write writes nothing, so assert the stored record beside the problem. The second write above still sends the tag of the version before the first, so it is the script that never read the first write's change, and the `412` hands it the order as it is now.

## Assert an action's outcomes

`action::<A>` sends the action's `selection` and `input`, and the answer's `records` hold each selected record's outcome:

```rust,ignore {title="tests/api.rs"}
let response = api
    .action::<MarkSelectedAsShipped>(json!({
        "selection": { "all": true, "read": "processing", "except": ["10270"] },
    }))
    .await;
response.assert_ok();
assert_eq!(response.json()["records"][0]["outcome"], "succeeded");
```

A selection that the list can't resolve, a filter that it doesn't offer, is a `422` at `/selection/filters/{name}`, and a token without `actions` a `403` whose `WWW-Authenticate` holds `insufficient_scope`.

## Follow a queued run

With `queue::fake()`, a queued action's call answers `202` and runs nothing. `assert_accepted()` checks the answer, and `run(location)` reads the run at its `Location`, whose `status` is `queued`. Run the batch's jobs with `app.job(job)` and its callback with `app.callback(finished).finally()`, from `queue.queued_run::<R, _>()`, as [Test actions](actions.md) does for a run from the pages; the run then reads `finished`, with each record's outcome in `records`. Another user's client gets a `404` at the same URL.

## Denied and unreachable records

Test what a script can't reach as well as what it can: a resource that opens nothing is a `404` for every method, an operation that it doesn't open the same `404`, a record outside the user's scope or under another tenant a `404`, and a policy's denial a `403`. A field that `without_fields` keeps out shows in no answer, an admin's included, and a query that sorts, filters or groups by it is a `422`.

## Helpers

The API's client starts from `app.halogen()`, beside the [testing helpers and assertions](reference.md) of the rest of the panel, and creates its token as the [access token](mcp.md#create-an-access-token) helper does.

| Helper | Does |
|---|---|
| [`app.halogen().api(&user)`](#call-the-http-api) | A client over the panel's HTTP API, with `scopes`, `only` and `token` |
| [`AssertsApi`](#assert-preconditions-and-problems) | `assert_problem`, `assert_problem_status`, `assert_precondition_required`, `assert_precondition_failed` and `assert_accepted` |

## See also

- How-to: [Serve an HTTP API](../integrations/http-api.md)
- Reference: [HTTP API requests and responses](../../shared/http-api.md)
- Testing: [Test the MCP server](mcp.md)
- Testing: [Test actions](actions.md)
