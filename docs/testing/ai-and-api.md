---
title: Test the MCP server, the API and the assistant
description: Test scoped credentials, MCP tools, HTTP API responses and assistant interactions without a real AI provider.
type: how-to
related:
  - ai-and-apis/access
  - ai-and-apis/mcp-server
  - ai-and-apis/http-api
  - ai-and-apis/assistant
prerequisites:
  - ai-and-apis
roadmap: [P55, P56, P59]
---

Test credentials, tool calls, API writes and assistant interactions under the access granted to their user.

Before you start: [Set up tests](set-up.md) and configure the panel's [AI access](../ai-and-apis/access.md).

## Create an access token

```rust,no_run,test_harness {title="tests/ai_access.rs"}
use app::admin::pages::ProfilePage;
use app::admin::resources::OrderResource;
use app::models::User;
use halogen::ai::Scope;
use halogen::events::AccessTokenCreated;
use halogen::testing::assert_security_event;
use laravel::event;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn a_token_authenticates_as_its_user(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let events = event::fake();
    let token = app.halogen().access_token(&staff)
        .scopes([Scope::Read])
        .only::<OrderResource>()
        .expires_in(30.days())
        .create().await?;
    let page = app.halogen().page::<ProfilePage>().acting_as(&staff).await;
    let access = page.assert_halogen().ai_access().expect("AI access is shown");
    assert_eq!(access.tokens.len(), 1);
    assert_security_event::<AccessTokenCreated>(&events, |event| {
        event.actor == json!(staff.id)
    });
    app.post("/admin/mcp")
        .header("authorization", format!("Bearer {token}"))
        .await
        .assert_status(501);
    Ok(())
}
```

Register `Panel::access_tokens::<AccessToken>()`, then create credentials through `app.halogen().access_token(&user)`. The builder bypasses profile password confirmation. It defaults to Read over every resource for the panel's longest token lifetime; use `scopes`, `only::<R>()`, `name` and `expires_in` to configure it.

For the credential endpoint exercised here, missing, expired or revoked credentials return `401`; a refused origin or panel user returns `403`. An authenticated MCP request returns `501`. A session cookie alone does not authenticate this endpoint.

`assert_halogen().ai_access()` reads the profile's token and connected-client state. Use [security-event assertions](events-and-notifications.md) for `AccessTokenCreated`, `AccessTokenRevoked`, `AiClientAuthorized`, `AiClientRevoked`, `AiScopeElevated` and `AiGrantRefused`.

## Call the MCP server's tools

Expose `MarkAsShipped` through `McpAccess::read().action::<MarkAsShipped>()` on `OrderResource` for this scenario. The action requires no confirmation:

```rust,ignore {title="tests/mcp.rs"}
use app::models::{Order, OrderStatus, User};
use halogen::ai::Scope;
use halogen::mcp::Tool;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_ai_client_ships_an_open_order(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = create!(Order::factory() { number: "10263" }).await?;
    let client = app
        .halogen()
        .mcp(&staff)
        .scopes([Scope::Read, Scope::Actions]);

    client
        .tools()
        .assert_listed([Tool::ListRecords, Tool::RunAction]);
    client.tools().assert_not_listed([Tool::DeleteRecord]);

    client
        .tool(
            Tool::ListRecords,
            json!({ "resource": "orders", "filters": { "status": "pending" } }),
        )
        .await
        .assert_ok();

    let input = json!({
        "resource": "orders",
        "action": "mark-as-shipped",
        "keys": ["10263"],
        "input": {}
    });
    client.tool(Tool::RunAction, input).await.assert_ok();
    assert_eq!(
        Order::find_or_fail(order.id).await?.status,
        OrderStatus::Shipped
    );
    Ok(())
}
```

`mcp(&user).scopes([..])` creates a test client for the panel's [MCP server](../ai-and-apis/mcp-server.md). Call a [tool](../ai-and-apis/mcp-tools.md) with `tool(Tool::ListRecords, input)` and check its result:

| Assertion | Checks |
|---|---|
| `assert_ok()` | Successful execution |
| `assert_structured(json)` | `structuredContent`, including projected records, counts and cursors |
| `assert_tool_error(..)` | Validation, stale-write or rate-limit errors |
| `assert_input_required()` | Confirmation for deletion or a confirming or destructive action |
| `tools().assert_listed([..])`, `assert_not_listed([..])` | Tools available to the credential |
| `assert_task_started::<A>()` | A queued-action task under `queue::fake()` |

Answer confirmation with `accept()` or `decline()` and check that only acceptance permits the retry. Calls intersect resource access, credential scopes and user policies. Out-of-scope records are not found, and fields excluded by `without_fields` cannot appear in results.

## Call the HTTP API

Configure `ApiAccess` on the resource for the reads, writes and bulk action in the test:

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

`api(&user).scopes([..])` provides a client for the panel's [HTTP API](../ai-and-apis/http-api.md). Use `get`, `patch` and `action` to exercise it, then inspect protocol results:

- `assert_problem(status, pointer)` checks a problem response and its input's JSON Pointer.
- `assert_precondition_failed()` checks `412` for an outdated `If-Match`. An omitted precondition returns `428`.
- `assert_accepted()` checks a queued action's `202` response and its run location.

A resource without `ApiAccess` returns `404`, including reads. Keep explicit tests for scopes and policies in addition to successful calls.

## Script the assistant

`halogen::testing::fake_assistant()` scripts the [assistant](../ai-and-apis/assistant.md) over the framework HTTP fake. Use `reply_with_tool_call("list-records", json!({..})).then_text("..")` to supply provider replies without network access.

Check tool arguments with `assert_assistant_called::<ListRecords>(..)`, write approval with `assert_approval_requested()`, and provider context with `assert_context_sent(..)`. Record data reaches that context only when the user shares it. `assert_rendered::<OrderResource>()` checks resource output; `assert_suggested(..)` checks proposed form edits.

`reply_with_composition(..)` supplies a composed screen of tables and widgets for resolution as the user. Assistant tools execute in-process with all four scopes, still constrained by resource access and user policies, and record origin `Assistant`.

## See also

- Guide: [Give AI clients access](../ai-and-apis/access.md)
- Reference: [MCP tools](../ai-and-apis/mcp-tools.md)
- Reference: [HTTP API](../ai-and-apis/http-api-reference.md)
- Guide: [The assistant](../ai-and-apis/assistant.md)
