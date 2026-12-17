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

Call the [MCP endpoint](../integrations/mcp-server.md) through the panel's middleware. With [test setup](set-up.md) and [credential storage](../integrations/access.md) in place, compare the tools a user can discover with the operations they can complete.

## Create an access token

`app.halogen().mcp(&user)` issues a read-only token on first use. Set `scopes`, `only::<R>()` and `only_tenants([&tenant])` to change its grant. To check issuance itself, create the token explicitly and pass it to the client.

::include[../../../rust/examples/shop/docs/testing/tests/samples/mcp.rs#testing/mcp/1]{meta='title="tests/mcp.rs"'}

The test imports `Scope`, `Tool` and `AccessTokenCreated`. Laravel for Rust's `ToSpan` supplies `30.days()`. The event predicate checks the actor. The client checks that staff can discover read tools for orders, then calls `ListRecords` and checks the structured resource name.

Direct issuance skips the profile password prompt. Test that prompt separately. The client also accepts an OAuth access token.

## Call the tools

Read the advertised schema and hints with `tools().await.definition(Tool::ListRecords)`. A listed tool can still refuse a particular record. For a tenant panel, select `tenant(&tenant)` before `mcp(&user)` and try records in two tenants.

| Request or result | Check |
|---|---|
| Successful read | `assert_ok()` and `assert_structured` for the expected subset |
| Record outside the scope | `assert_tool_error("not_found")` |
| Excluded field | Inspect `structured()` for the key's absence |
| Application text | `assert_untrusted(text)` for its boundary |
| Stale write | `assert_tool_error("stale")` and a fresh database read |
| Unknown tool | `call("tools/call", params)` and `assert_error_code(-32602)` |
| Expired or revoked grant | `assert_status(401)` on the HTTP response |

## Confirm a call

Open deletes with `AiAccess::read().delete()` on the orders resource, and call as an admin with the read and delete scopes. The tool's key is the record's route key, the order number, which the list tool returns.

::include[../../../rust/examples/shop/docs/testing/tests/samples/mcp.rs#testing/mcp/2]{meta='title="tests/mcp.rs"'}

Check that the order survives both the initial prompt and a decline. Accept a fresh prompt and check the deletion. Reusing that prompt gives `invalid_confirmation`.

`assert_input_required()` returns the prompt text. The client repeats the original arguments and state with `accept`, `decline` or `cancel`. Use `answer(&asked, json!(..))` for another result. Advance the clock with `app.travel(6.minutes())` to check expiry.

The client supports form elicitation by default. Set `capabilities(json!({ "elicitation": { "url": {} } }))` to check a link with `assert_input_required_at(url)`. With empty capabilities, expect `confirmation_unavailable`.

## Follow a queued run

Keep a `laravel::queue::fake()` handle alive during `Tool::RunAction`. Give the client both form elicitation and the tasks extension.

```json
{
  "elicitation": { "form": {} },
  "extensions": { "io.modelcontextprotocol/tasks": {} }
}
```

After confirmation, `assert_task_started::<A>(&queue)` checks the recorded action and returns its task ID. Read the status with `task(&id)` or cancel pending jobs with `cancel_task(&id)`. Without the extension, look for `queued: true` and a batch handle in `run`.

## See also

- Reference | [MCP tools, results and confirmation](../../shared/mcp-tools.md)
- Testing | [Test authorization](authorization.md)
- Reference | [Testing helpers and assertions](reference.md)
- Explanation | [The life of a write](../concepts/writes.md)
