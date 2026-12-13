---
title: Test the MCP server
description: Check which tools a credential can use, inspect structured results and verify confirmation, policy denials and queued actions.
type: how-to
related:
  - testing/index
  - integrations/mcp-server
  - concepts/writes
  - shared/mcp-tools
prerequisites:
  - testing/set-up
---

Use `app.halogen().mcp(&user)` to send requests through the panel's [MCP endpoint](../integrations/mcp-server.md). The test client exercises the same middleware and tool handlers as a connected assistant. The server and its public testing helpers are covered by the 1.0 compatibility promise.

Set up [the test application](set-up.md) and [credential storage](../integrations/access.md) first.

## Create an access token

The test client creates a read-only personal access token on its first request. Use `scopes` and `only::<R>()` to change the grant. To test the token itself, issue it explicitly and pass its plain text to `token`.

This test grants read access to orders for 30 days. It checks the creation event, the tools the client can see and a call to the list tool.

```rust,no_run,test_harness {title="tests/mcp.rs"}
use app::admin::resources::OrderResource;
use app::models::User;
use halogen::ai::Scope;
use halogen::events::AccessTokenCreated;
use halogen::mcp::Tool;
use halogen::testing::assert_security_event;
use halogen::testing::prelude::*;
use laravel::event;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn staff_can_list_orders_with_a_read_token(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let events = event::fake();
    let token = app
        .halogen()
        .access_token(&staff)
        .scopes([Scope::Read])
        .only::<OrderResource>()
        .expires_in(30.days())
        .create()
        .await?;
    assert_security_event::<AccessTokenCreated>(&events, |event| {
        event.actor == json!(staff.id)
    });

    let client = app.halogen().mcp(&staff).token(token);
    client.tools().await
        .assert_listed([Tool::DescribeResources, Tool::ListRecords])
        .assert_not_listed([Tool::UpdateRecord, Tool::RunAction]);
    client.tool(Tool::ListRecords, json!({ "resource": "orders" })).await
        .assert_ok()
        .assert_structured(json!({ "resource": "orders" }));
    Ok(())
}
```

Issuing a token this way skips the profile's password prompt. Test the prompt separately. You can also pass an OAuth access token to `token`.

## Call the tools

`tools().await.definition(Tool::ListRecords)` gives you the advertised schema and hints. Inspect the allowed resources, then test a request the user must be unable to complete. Listing a tool doesn't imply access to every record.

| Case | Assertion |
|---|---|
| Allowed read | `assert_ok()` and `assert_structured(json!(..))` check the expected subset. |
| Record outside the user's scope | `assert_tool_error("not_found")` |
| Excluded field | Inspect `structured()` and check that the key is absent. |
| Application text in the reply | `assert_untrusted(text)` checks the text block's boundary. |
| Stale update | `assert_tool_error("stale")`, then read the stored record to verify it didn't change. |
| Unknown tool | `call("tools/call", params)` followed by `assert_error_code(-32602)` |
| Expired or revoked token | `assert_status(401)` on the HTTP response |

For a tenant, start with `app.halogen().tenant(&tenant).mcp(&user)`. Check a record from another tenant as well as a record the caller owns.

## Confirm a call

Enable `McpAccess::read().delete()` on the orders resource for this example. Shop permits only an administrator to delete an order. Check the stored record before answering the prompt and after declining it. Use a fresh prompt for acceptance.

```rust,no_run,test_harness {title="tests/mcp.rs"}
use app::models::{Order, User};
use halogen::ai::Scope;
use halogen::mcp::Tool;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn deleting_an_order_requires_confirmation(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let order = Order::factory().create().await?;
    let client = app.halogen().mcp(&admin).scopes([Scope::Read, Scope::Delete]);
    let args = json!({ "resource": "orders", "key": order.id });

    let asked = client.tool(Tool::DeleteRecord, args.clone()).await;
    asked.assert_input_required();
    assert!(Order::find(order.id).await?.is_some());
    client.decline(&asked).await.assert_tool_error("cancelled");
    assert!(Order::find(order.id).await?.is_some());

    let asked = client.tool(Tool::DeleteRecord, args).await;
    client.accept(&asked).await.assert_ok();
    assert!(Order::find(order.id).await?.is_none());
    client.accept(&asked).await.assert_tool_error("invalid_confirmation");
    Ok(())
}
```

`assert_input_required()` returns the message shown to the user. `accept`, `decline` and `cancel` repeat the original arguments and state. Use `answer(&asked, json!(..))` for a specific elicitation result. Advance time with `app.travel(6.minutes())` to check expiry.

The client declares form elicitation by default. Replace its capabilities with `capabilities(json!({ "elicitation": { "url": {} } }))` to test a link using `assert_input_required_at(url)`. With `capabilities(json!({}))`, expect `confirmation_unavailable`.

## Follow a queued run

Keep a `laravel::queue::fake()` handle alive while you call `Tool::RunAction`. Include the tasks extension in the capabilities you pass to the client.

```json
{
  "elicitation": { "form": {} },
  "extensions": { "io.modelcontextprotocol/tasks": {} }
}
```

After any confirmation, `assert_task_started::<A>(&queue)` checks that the fake recorded action `A` and returns the task ID. Use `get_task(&id)` to read its status and `cancel_task(&id)` to cancel pending jobs. Without the extension, check for `queued: true` and a batch handle in `run`.

## See also

- Reference | [MCP tools, results and confirmation](../../shared/mcp-tools.md)
- Testing | [Test authorization](authorization.md)
- Reference | [Testing helpers and assertions](reference.md)
- Explanation | [The life of a write](../concepts/writes.md)
