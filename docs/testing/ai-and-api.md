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

Test what an AI client, a script and the in-panel assistant may reach and change, as the user whose credential they carry, with no network and no real provider.

Before you start: [Set up tests](set-up.md), and a panel with [AI access](../ai-and-apis/access.md).

## Create an access token

`app.halogen().access_token(&user)` creates a token without the profile's password confirmation. It defaults to Read on every resource for the panel's longest lifetime. `scopes`, `only::<R>()`, `name` and `expires_in` narrow or name it. Register the token store with `Panel::access_tokens::<AccessToken>()` first.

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

The resource server returns `401` for a missing, expired or revoked credential, and `403` for a foreign origin or a user the panel refuses. An authenticated MCP call returns `501`. The panel's session cookie isn't a bearer credential.

`assert_halogen().ai_access()` reads the profile's `AiAccessState`, including tokens and connected clients. The security events `AccessTokenCreated`, `AccessTokenRevoked`, `AiClientAuthorized`, `AiClientRevoked`, `AiScopeElevated` and `AiGrantRefused` are checked with `assert_security_event` as described in [Test events and notifications](events-and-notifications.md).

## Call the MCP server's tools

Expose `MarkAsShipped` with `McpAccess::read().action::<MarkAsShipped>()` on `OrderResource` before running this test. This action has no confirmation requirement. For a destructive action, check `assert_input_required()`, then answer with `accept()` or `decline()` instead.

`app.halogen().mcp(&user).scopes([..])` returns a client over the panel's [MCP server](../ai-and-apis/mcp-server.md), signed in as the user with that grant. `tool(Tool::ListRecords, input)` calls one of its [tools](../ai-and-apis/mcp-tools.md), and the result's assertions read it:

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

- `assert_ok()` checks that a call succeeded, and `assert_structured(json)` the result's `structuredContent`: the rows of the table's projection, its count and the `next` cursor of `list-records`, or the View page's projection and the version of `get-record`;
- `assert_tool_error(..)` checks a tool error, as a validation failure that names each field, a stale update, or a write past the rate limit;
- `assert_input_required()` checks that a delete, or an action with `requires_confirmation()` or `destructive()`, asked for the user's confirmation, and `.accept()` and `.decline()` answer it, so only an accepted retry runs;
- `tools().assert_listed([..])` and `assert_not_listed([..])` check which tools the credential reaches, as the resource's `McpAccess` and the grant allow;
- `assert_task_started::<A>()`, over `queue::fake()`, checks that a queued action answered with a task.

Every call goes through the same check as the panel: the resource's AI access, the credential's scopes and the policy method the panel would call for the same record, so a record outside the user's scope is "not found", and a field kept out by `without_fields` never reaches a result.

## Call the HTTP API

`app.halogen().api(&user).scopes([..])` returns a client over the panel's [HTTP API](../ai-and-apis/http-api.md), with `get::<R>(..)`, `patch(..)` and `action::<A>(..)`, and assertions for the answers that HTTP's own rules give:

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

- `assert_problem(status, pointer)` checks an `application/problem+json` error and the JSON Pointer of the input it names;
- `assert_precondition_failed()` checks a `412` for a write whose `If-Match` names an older version; a write without `If-Match` answers `428`;
- `assert_accepted()` checks the `202` of a queued action, whose `Location` leads to its run.

Configure the resource’s `ApiAccess` to allow the reads, updates and bulk action in the test. Nothing reaches the API until the resource opens it with its `ApiAccess`, so a resource without one answers `404`, reads included.

## Script the assistant

`halogen::testing::fake_assistant()` scripts the [assistant](../ai-and-apis/assistant.md)'s provider over the framework's HTTP fake, with no network: `.reply_with_tool_call("list-records", json!({..}))` makes the model call a tool, and `.then_text("..")` makes it answer. The assertions then read what the assistant did as the user:

- `assert_assistant_called::<ListRecords>(..)` checks a tool call and its arguments;
- `assert_approval_requested()` checks that a write waited for the user's approval;
- `assert_context_sent(..)` checks what the page shared with the provider, which holds no record unless the user shared it;
- `assert_rendered::<OrderResource>()` checks that a result showed as the resource's table or record;
- `assert_suggested(..)` checks a suggested edit to the open form, which the user applies or dismisses.

`reply_with_composition(..)` makes the model compose a screen of tables and widgets, which the panel resolves for the user and opens as a page. The assistant's tools are the MCP server's, called in the process with a grant of all four scopes, so the resources' AI access and the user's policies decide what it reaches, and every call is logged with the origin `Assistant`.

## See also

- Guide: [Give AI clients access](../ai-and-apis/access.md)
- Reference: [MCP tools](../ai-and-apis/mcp-tools.md)
- Reference: [HTTP API](../ai-and-apis/http-api-reference.md)
- Guide: [The assistant](../ai-and-apis/assistant.md)
