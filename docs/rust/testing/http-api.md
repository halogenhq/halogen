---
title: Test the HTTP API
description: Check API scopes, validation problems, version preconditions and queued results.
type: how-to
related:
  - testing/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - testing/set-up
roadmap: [P59]
---

Test script-visible API responses under the credential’s scopes and the user’s policy. Configure [API access](../integrations/http-api.md) and [tests](set-up.md) first.

## Call the HTTP API

Declare the resource’s `ApiAccess`, then create `api(&user).scopes(..)`. Read the record, retain its ETag and send it with `If-Match` on writes. Inspect validation with `assert_problem(status, pointer)` and stale writes with `assert_precondition_failed()`.

A missing precondition returns `428`; an outdated one returns `412`. Check `assert_accepted()` for a queued action’s `202` and run location. Resources without API access return `404`, including reads. Test denied scopes and policies as well as successful calls.

```rust,ignore {title="tests/api.rs"}
use app::admin::actions::MarkSelectedAsShipped;
use app::admin::resources::OrderResource;
use app::models::{Order, User};
use halogen::ai::Scope;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_script_ships_the_orders_it_read(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = create!(Order::factory() { number: "10263" }).await?;
    let api =
        app.halogen()
            .api(&staff)
            .scopes([Scope::Read, Scope::Write, Scope::Actions]);

    let read = api.get::<OrderResource>(&order.number).await.assert_ok();
    let etag = read.header("etag").expect("the order's version").to_owned();

    api.patch::<OrderResource>(&order.number, json!({ "shipping_country": "" }))
        .header("if-match", etag.as_str())
        .await
        .assert_problem(422, "/shipping_country");
    order.clone().update().notes("Leave at the door").await?;
    api.patch::<OrderResource>(&order.number, json!({ "shipping_country": "Japan" }))
        .header("if-match", etag.as_str())
        .await
        .assert_precondition_failed();

    api.action::<MarkSelectedAsShipped>(json!({
        "selection": { "keys": ["10263"] },
        "input": {}
    }))
    .await
    .assert_ok();
    Ok(())
}
```

## Denied and malformed requests

Assert the problem response and the stored record together. A validation problem must identify the intended JSON Pointer while leaving storage unchanged. Use a record outside the resource scope to verify that a credential cannot reach it. The [shared API reference](../../shared/http-api.md) defines the response envelope.

## Helpers

The API client starts from `app.halogen()`, beside the [testing helpers and assertions](reference.md) of the rest of the panel, and the [access token](mcp.md#create-an-access-token) helper that creates its credential.

| Helper | Does |
|---|---|
| [`app.halogen().api(&user).scopes(..)`](#call-the-http-api) | A client over the panel's HTTP API, with `get`, `patch` and `action` |

## See also

- Explanation: [One panel, three interfaces](../concepts/three-doors.md)
- Testing: [Test the MCP server](mcp.md)
- Reference: [HTTP API requests and responses](../../shared/http-api.md)
