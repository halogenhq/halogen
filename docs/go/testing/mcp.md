---
title: Test the MCP server
description: Call a Go panel's MCP server as a user's AI client, and assert its tools, results, confirmations, policy denials and queued runs.
type: how-to
related:
  - testing/index
  - integrations/mcp-server
  - getting-started/how-it-works
prerequisites:
  - testing/set-up
---

Call the [MCP server](../../integrations/mcp-server.md) as a user's AI client does, through the panel's middleware, with the same grants, policies and confirmations. [Set up your tests](set-up.md) and the [token store](../../integrations/access.md) first. Then compare the tools that a user discovers with the operations that they can complete.

## Create an access token

`halogentest.NewMCP(t, client, "admin", "/admin/mcp", &staff)` returns a client that acts as the user. Its first request creates a personal access token of the user's, with read over every resource. `Scopes`, `Only("orders")` and `OnlyTenants(&northShop)` change its grant. To choose the token's lifetime too, create it with `CreateAccessToken` and hand it to the client with `Token`:

::include[../../../go/examples/shop/docs/testing/mcp/tests/mcp_test.go#testing/mcp/1]{meta='title="tests/mcp_test.go"'}

`withMCP` serves the panel of [Serve an MCP server](../../integrations/mcp-server.md#enable-the-server) in place of Shop's. The client checks that staff discover the read tools and no write, calls `list-records`, and checks the resource's name in the structured result.

`CreateAccessToken` skips the account page's password confirmation and dispatches no event, so [test that page's own request](../../integrations/access.md#let-users-create-tokens) apart. `Token` takes an OAuth access token too.

## Call the tools

`Tools()` lists the tools that the client reaches, and `Definition("list-records")` returns one with the schemas and the hints that it advertises. A listed tool can still refuse a particular record. In a panel with tenants, the endpoint names the tenant, as `/admin/north-shop/mcp`: try records of two tenants.

| Request or result | Check |
|---|---|
| Successful read | `AssertOK()`, and `AssertStructured` for the expected subset |
| Record outside the scope | `AssertToolError("not_found")` |
| Excluded field | `Structured[T]()` for its absence, or `AssertDontSee(text)` for its value |
| Application text | `AssertUntrusted(text)` for its boundary |
| Stale write | `AssertToolError("stale")` and a fresh database read |
| Unknown tool | `Call("tools/call", params)` and `AssertErrorCode(-32602)` |
| Expired or revoked grant | `AssertStatus(401)` on the HTTP response |

## Confirm a call

The orders of the `withMCP` panel open their delete to AI clients with `Delete()` in their `AI` access. Call as an admin, with the `read` and `delete` scopes. The tool's key is the record's route key, the order's number, which `list-records` returns:

::include[../../../go/examples/shop/docs/testing/mcp/tests/confirmation_test.go#testing/mcp/2]{meta='title="tests/confirmation_test.go"'}

The order survives the first call and a decline. Accepting a fresh prompt deletes it, and accepting that prompt again gives `invalid_confirmation`.

`AssertInputRequired()` returns the prompt's text. `Accept`, `Decline` and `Cancel` repeat the original arguments with the state that the prompt gave, and `Answer(asked, result)` sends another result. A prompt expires after five minutes: move the clock with `client.Travel(6 * time.Minute)` to check it.

The client declares form elicitation unless `Capabilities` says otherwise. Pass it `{"elicitation": {"url": {}}}` as a map for a client that opens links alone, and check the link with `AssertInputRequiredAt(url)`. With an empty map, expect `confirmation_unavailable`.

## Follow a queued run

Start the client with `laraveltest.Queue("database")`, which keeps the run's batch, since the queue's fake keeps none. Give the MCP client both form elicitation and the tasks extension, as a map of this shape:

```json
{
  "elicitation": { "form": {} },
  "extensions": { "io.modelcontextprotocol/tasks": {} }
}
```

After `run-action`, and its confirmation where the action asks for one, `AssertTaskStarted()` returns the task's ID. `client.Command("queue:work --stop-when-empty")` runs the jobs as a worker does. Read the task's status with `Task(id)`, or cancel its pending jobs with `CancelTask(id)`. Without the extension, the result holds `queued: true` and the batch's handle in `run`.

## See also

- Reference: [AI tools, results and confirmation](../../integrations/mcp-server.md#ai-tools)
- Testing: [Test authorization](authorization.md)
- Reference: [Testing helpers and assertions](reference.md)
- Explanation: [The life of a write](../../getting-started/how-it-works.md#writes)
