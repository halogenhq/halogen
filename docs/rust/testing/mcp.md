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

Call the [MCP server](../integrations/mcp-server.md) as a user's AI client does, through the panel's middleware, with the same grants, policies and confirmations. [Set up your tests](set-up.md) and the [token store](../integrations/access.md), then compare the tools that a user discovers with the operations that they can complete.

## Create an access token

`app.halogen().mcp(&user)` returns a client whose first request creates a read-only personal access token of the user's. `scopes`, `only::<R>()` and `only_tenants([&tenant])` change its grant. To choose the token's lifetime too, create it with `access_token` and hand it over with `token`:

::include[../../../rust/examples/shop/docs/testing/tests/samples/mcp.rs#testing/mcp/1]{meta='title="tests/mcp.rs"'}

The token's creation dispatches `AccessTokenCreated`, whose actor `assert_security_event` checks on the event fake. The client checks that staff discover the read tools and no write, then calls `ListRecords` and checks the name of the resource in the structured result.

`access_token` skips the account page's password confirmation, so test that prompt apart. `token` takes an OAuth access token too.

## Call the tools

`tools().await.definition(Tool::ListRecords)` returns a tool with the schemas and the hints that it advertises. A listed tool can still refuse a particular record. In a panel with tenants, `tenant(&tenant)` before `mcp(&user)` calls the tenant's endpoint: try records of two tenants.

| Request or result | Check |
|---|---|
| Successful read | `assert_ok()`, and `assert_structured` for the expected subset |
| Record outside the scope | `assert_tool_error("not_found")` |
| Excluded field | `structured()` for the key's absence |
| Application text | `assert_untrusted(text)` for its boundary |
| Stale write | `assert_tool_error("stale")` and a fresh database read |
| Unknown tool | `call("tools/call", params)` and `assert_error_code(-32602)` |
| Expired or revoked grant | `assert_status(401)` on the HTTP response |

## Confirm a call

Shop's orders open their deletes to AI clients with `AiAccess::read().delete()` in `fn ai`. Call as an admin, with the read and delete scopes. The tool's key is the record's route key, the order's number, which `ListRecords` returns:

::include[../../../rust/examples/shop/docs/testing/tests/samples/mcp.rs#testing/mcp/2]{meta='title="tests/mcp.rs"'}

The order survives the first call and a decline. Accepting a fresh prompt deletes it, and accepting that prompt again gives `invalid_confirmation`.

`assert_input_required()` returns the prompt's text. `accept`, `decline` and `cancel` repeat the original arguments with the state, and `answer(&asked, json!(..))` sends another result. A prompt expires after five minutes: move the clock with `app.travel(6.minutes())` to check it.

The client declares form elicitation unless `capabilities` says otherwise. Pass it `json!({ "elicitation": { "url": {} } })`, and check the link with `assert_input_required_at(url)`. With `json!({})`, expect `confirmation_unavailable`.

## Follow a queued run

Keep a `laravel::queue::fake()` handle alive while the client calls `Tool::RunAction`. Give the client both form elicitation and the tasks extension:

```json
{
  "elicitation": { "form": {} },
  "extensions": { "io.modelcontextprotocol/tasks": {} }
}
```

After the run, and its confirmation where the action asks for one, `assert_task_started::<A>(&queue)` checks that the fake recorded the action and returns the task's ID. Read the status with `task(&id)`, or cancel the pending jobs with `cancel_task(&id)`. Without the extension, look for `queued: true` and a batch's handle in `run`.

## See also

- Reference: [MCP tools, results and confirmation](../../shared/mcp-tools.md)
- Testing: [Test authorization](authorization.md)
- Reference: [Testing helpers and assertions](reference.md)
- Explanation: [The life of a write](../concepts/writes.md)
