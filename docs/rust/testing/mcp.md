---
title: Test the MCP server
description: Test personal credentials, scoped tool availability, confirmations and denied MCP calls.
type: how-to
related:
  - testing/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - testing/set-up
roadmap: [P55]
---

Test credential boundaries and tool results as the user who grants access. Configure [AI access](../integrations/access.md) and [tests](set-up.md) first.

## Create an access token

Register `access_tokens::<AccessToken>()` before using `access_token(&user)`. Configure scopes, resource restrictions, name and lifetime, then create the credential. The helper bypasses profile password confirmation. Its default grants Read over every resource for the longest panel token lifetime.

Test missing, expired and revoked credentials (`401`), refused origins and panel users (`403`), and session-only requests. Shop’s authenticated transport returns `501`. The access profile and the [token events](../integrations/access.md#follow-token-and-client-events) expose creation and revocation without token secrets.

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

## Call the MCP server's tools

Configure resource MCP access before calling `mcp(&user).scopes(..)`. Tool availability and execution intersect the credential, resource access and user policy. Assert structured results, tool errors and omitted fields, alongside out-of-scope records.

Confirmation uses `assert_input_required`, then `accept` or `decline`; only acceptance permits retry. Under a queue fake, check the queued task type. The [shared tool reference](../../shared/mcp-tools.md) defines protocol inputs and results.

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

| Assertion | Checks |
|---|---|
| `assert_ok()` | Successful execution |
| `assert_structured(json)` | `structuredContent`, including projected records, counts and cursors |
| `assert_tool_error(..)` | Validation, stale-write or rate-limit errors |
| `assert_input_required()` | Confirmation for deletion or a confirming or destructive action |
| `tools().assert_listed([..])`, `assert_not_listed([..])` | Tools available to the credential |
| `assert_task_started::<A>()` | A queued-action task under `queue::fake()` |

## Helpers

Credential helpers ship with AI access; the MCP client follows the server's declaration. Both start from `app.halogen()`, beside the [testing helpers and assertions](reference.md) of the rest of the panel.

| Helper | Does |
|---|---|
| [`app.halogen().access_token(&user)`](#create-an-access-token) | Creates a personal access token with `scopes`, `only::<R>()` and `expires_in`, and returns its plain text |
| [`app.halogen().mcp(&user).scopes(..)`](#call-the-mcp-servers-tools) | A client over the panel's MCP server, with `tool`, `tools`, `accept` and `decline` |

## See also

- How-to: [Serve an MCP server](../integrations/mcp-server.md)
- Reference: [MCP tools, results and confirmation](../../shared/mcp-tools.md)
- Testing: [Test authorization](authorization.md)
