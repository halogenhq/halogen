---
title: Test the MCP server
description: Test personal access tokens, the tools a credential reaches, their results and errors, the user's confirmation and queued runs as tasks.
type: how-to
related:
  - testing/index
  - integrations/mcp-server
  - concepts/writes
prerequisites:
  - testing/set-up
roadmap: [P55]
---

Test what an AI client reaches through the panel's MCP server as the user whose credential it holds: the tools it lists, what each answers, what the user confirms first and what runs on the queue. Set up [AI access](../integrations/access.md) and [the tests](set-up.md) first. The server and these helpers are experimental, outside 1.0's compatibility promise.

## Create an access token

With `access_tokens::<AccessToken>()` registered, `access_token(&user)` creates a personal access token of the user's and answers its plain text. Its scopes, the resources it's narrowed to, its name and its lifetime are the test's to set, and it grants `read` over every resource, for the panel's longest lifetime, unless the test sets them. It skips the profile's password confirmation, which a test of the profile page checks on its own.

```rust,no_run,test_harness {title="tests/ai_access.rs"}
use app::admin::pages::ProfilePage;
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
async fn a_token_authenticates_as_its_user(app: Application) -> laravel::Result<()> {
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
    let page = app.halogen().page::<ProfilePage>().acting_as(&staff).await;
    let access = page.assert_halogen().ai_access().expect("AI access is shown");
    assert_eq!(access.tokens.len(), 1);
    assert_security_event::<AccessTokenCreated>(&events, |event| event.actor == json!(staff.id));
    app.halogen()
        .mcp(&staff)
        .token(token)
        .tools()
        .await
        .assert_listed([Tool::DescribeResources, Tool::ListRecords, Tool::GetRecord])
        .assert_not_listed([Tool::UpdateRecord, Tool::RunAction]);
    Ok(())
}
```

Test a missing, expired or revoked credential (`401`), a refused origin or a user whom the panel refuses (`403`), and a request with the session alone. The profile and [the token events](../integrations/access.md#follow-token-and-client-events) show a token's creation and revocation without its secret.

## Call the tools

`app.halogen().mcp(&user)` is a client of the panel's server that acts as `user`, through a personal access token that its first call creates, with `read` alone unless `scopes(..)` grants more and `only::<R>()` narrows it. After `tenant(&tenant)`, it calls the tenant's endpoint. Each call speaks MCP 2026-07-28 and declares form elicitation, which `capabilities(json!(..))` replaces.

```rust,ignore {title="tests/mcp.rs"}
use app::models::{Order, OrderStatus, User};
use halogen::ai::Scope;
use halogen::mcp::Tool;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_ai_client_ships_the_processing_orders(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = create!(Order::factory() { number: "10263", status: OrderStatus::Processing }).await?;
    let client = app.halogen().mcp(&staff).scopes([Scope::Read, Scope::Actions]);

    client
        .tools()
        .await
        .assert_listed([Tool::ListRecords, Tool::RunAction])
        .assert_not_listed([Tool::DeleteRecord]);
    client
        .tool(Tool::ListRecords, json!({ "resource": "orders", "read": "processing" }))
        .await
        .assert_ok()
        .assert_structured(json!({ "resource": "orders", "count": 1 }));
    client
        .tool(
            Tool::RunAction,
            json!({
                "resource": "orders",
                "action": "mark-selected-as-shipped",
                "selection": { "all": true, "read": "processing" },
            }),
        )
        .await
        .assert_ok()
        .assert_structured(json!({ "outcomes": [{ "key": "10263", "outcome": "succeeded" }] }));
    assert_eq!(Order::find_or_fail(order.id).await?.status, OrderStatus::Shipped);
    Ok(())
}
```

Assert what a client mustn't reach as well: a record outside the user's scope answers `not_found`, a field kept out appears in no result, and a stale version answers `stale` with the current values.

## Confirm a call

A call that the user confirms first answers `assert_input_required()`, which gives the message that the client shows. `accept(&asked)`, `decline(&asked)` and `cancel(&asked)` call the tool again with the same arguments, the state it answered and the user's answer, and `answer(&asked, json!(..))` with any elicitation result:

```rust,ignore {title="tests/mcp.rs"}
let client = app.halogen().mcp(&staff).scopes([Scope::Read, Scope::Delete]);
let asked = client
    .tool(Tool::DeleteRecord, json!({ "resource": "orders", "key": "10263" }))
    .await;
assert_eq!(asked.assert_input_required(), "Delete “#10263”?");
assert!(Order::find(order.id).await?.is_some());
client.decline(&asked).await.assert_tool_error("cancelled");
let asked = client
    .tool(Tool::DeleteRecord, json!({ "resource": "orders", "key": "10263" }))
    .await;
client.accept(&asked).await.assert_ok();
client.accept(&asked).await.assert_tool_error("invalid_confirmation");
```

A client that opens links alone, `capabilities(json!({ "elicitation": { "url": {} } }))`, answers `assert_input_required_at(url)` with the panel's page, and one without elicitation, `capabilities(json!({}))`, the tool error `confirmation_unavailable`. `app.travel(6.minutes())` before the answer tests an expired confirmation.

## Follow a queued run

Under `queue::fake()`, a client that declares MCP's tasks extension starts a task, which `assert_task_started::<A>(&queue)` checks and whose ID it gives. `get_task(&id)` and `cancel_task(&id)` send `tasks/get` and `tasks/cancel`:

```rust,ignore {title="tests/mcp.rs"}
let queue = queue::fake();
let client = app
    .halogen()
    .mcp(&staff)
    .scopes([Scope::Read, Scope::Actions])
    .capabilities(json!({ "elicitation": { "form": {} }, "extensions": { "io.modelcontextprotocol/tasks": {} } }));
let started = client
    .tool(Tool::RunAction, json!({ "resource": "orders", "action": "export-invoices", "keys": [] }))
    .await;
let task = started.assert_task_started::<ExportInvoices>(&queue);
assert_eq!(client.get_task(&task).await.assert_ok().result()["status"], "working");
client.cancel_task(&task).await.assert_ok();
```

Without the extension, the call answers at once with `queued: true` and the batch's handle in `run`.

## Assertions

| Assertion | Checks |
|---|---|
| `assert_ok()` | The tool answered without an error |
| `assert_structured(json!(..))` | `structuredContent` holds these keys and values |
| `assert_tool_error(code)` | The tool error `code`, such as `not_found`, `invalid`, `stale` or `cancelled` |
| `assert_untrusted(text)` | `text` comes back only inside the untrusted data's boundary |
| `assert_input_required()` | A form that asks the user to confirm, whose message it gives |
| `assert_input_required_at(url)` | A link to the panel's page that confirms the call |
| `assert_task_started::<A>(&queue)` | A task of the queued run of `A`, whose ID it gives |
| `tools().await.assert_listed([..])`, `assert_not_listed([..])` | The tools that the client reaches |
| `call(method, params)` with `assert_error_code(code)` | A JSON-RPC request of any method, and its error |

## Helpers

| Helper | Does |
|---|---|
| [`app.halogen().access_token(&user)`](#create-an-access-token) | Creates a personal access token with `scopes`, `only::<R>()` and `expires_in`, and answers its plain text |
| [`app.halogen().mcp(&user)`](#call-the-tools) | A client of the server with `scopes`, `only::<R>()`, `token`, `capabilities`, `tool`, `tools` and `call` |
| [`accept`, `decline`, `cancel`, `answer`](#confirm-a-call) | The tool called again with the user's answer to its confirmation |
| [`get_task`, `cancel_task`](#follow-a-queued-run) | `tasks/get` and `tasks/cancel` of a started task |

They start from `app.halogen()`, beside [the panel's other test helpers](reference.md).

## See also

- How-to: [Serve an MCP server](../integrations/mcp-server.md)
- Reference: [MCP tools, results and confirmation](../../shared/mcp-tools.md)
- Testing: [Test authorization](authorization.md)
