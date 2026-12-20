---
title: Connect an MCP client
description: Connect an AI client to a panel over Streamable HTTP, choose a credential and check access with a read-only request.
type: how-to
related:
  - shared/ai-tools
  - integrations/access
  - integrations/oauth
prerequisites:
  - concepts/three-doors
---

Connect an AI client, such as Claude, ChatGPT or VS Code, to a panel to look up records as yourself. Start with a read-only grant on one resource, then check that the client sees the records you expect.

The application must [serve the MCP server](../rust/integrations/mcp-server.md). The server and its [tools](ai-tools.md) are stable at 1.0. The panel's own [assistant](../rust/integrations/assistant.md) needs no connection, and the [tools for coding agents](../rust/getting-started/coding-agents.md) are a separate local server for work on the application's code.

## Find the endpoint

A panel at `https://shop.example.com/admin` serves its MCP server at `https://shop.example.com/admin/mcp`. When you create a personal access token in the **AI access** section of your account, the dialog shows the **MCP server URL** beside the token.

In a panel with tenants, the server works under a tenant's URL, such as `https://shop.example.com/admin/north-shop/mcp`, which the dialog shows when you create the token in that tenant. You must belong to that tenant. The panel's own endpoint answers every call with `403`, since what you may do there depends on the tenant.

## Choose how the client signs in

Use [OAuth](../rust/integrations/oauth.md) when the client supports it. The client opens the panel's consent page in your browser, where you sign in. Check the client's name and address, the server, the scopes, the resources and the tenants before you choose **Allow**. A client that needs more asks again, and keeps what you allowed before.

For a client that takes a custom header instead, create a [personal access token](../rust/integrations/access.md) for the resources you need. Keep the token in the client's credential store or environment. Set its `Authorization` header to this value, with the token in place of the placeholder:

```text
Bearer <token>
```

Keep credentials out of project files. Give each person their own connection, so that the panel applies their policies and records each write as theirs.

## Add the server to the client

Add a remote MCP server over Streamable HTTP. Enter the endpoint, choose the sign-in method and connect. Check that the machine that runs the client reaches the panel.

| Where the client runs | What to check |
|---|---|
| A hosted service, such as Claude or ChatGPT | The workspace allows a custom connector, and the service reaches the HTTPS URL. Complete the consent in the browser. |
| A terminal, such as Claude Code | The running process reaches the panel and reads the configured credential. |
| An editor, such as VS Code | A remote workspace or a container reaches the panel from where the extension runs. |

## Check a read

Ask the client to describe the resources that it can read. It calls `describe-resources`. If it lists `orders`, ask for the first ten orders. Its call of `list-records` takes these arguments:

```json
{ "resource": "orders", "per_page": 10 }
```

Compare the result with the orders that you see in the panel, in the same tenant. A resource that's missing is one that the panel closes to AI, that your credential leaves out, or that your policy refuses. An empty list means that no record you may read matches.

## Check a confirmation

If your work needs an action that asks for confirmation, try it on a test record and decline the prompt. Check that the record didn't change. A client that takes only URL elicitation sends you to the panel's own modal to confirm the action there.

The panel asks for your answer even when the client approves tool calls by itself. A client that can't ask gets `confirmation_unavailable`, and nothing runs.

## Troubleshoot

| Symptom | Next step |
|---|---|
| HTTP `401` | Check the bearer header, or reconnect a credential that expired or was revoked. |
| HTTP `403` with `insufficient_scope` | Read the scope that the challenge names, and grant it only when the task needs it. Your policies still apply. |
| HTTP `404` under a tenant | Check the tenant's segment and your membership, and the tenants that your token works in. |
| No write tools | Check what the resource opens to AI and the credential's scopes. |
| `confirmation_unavailable` | Use a client on MCP 2026-07-28 or later with elicitation, or run the action in the panel. |
| A timeout | Check that the client reaches the URL from where it runs. |

When you stop using a connection, revoke its token or disconnect the client in **AI access**. Revoke it at once if its secret may have leaked.

## See also

- Reference: [AI tools, results and confirmation](ai-tools.md)
- Explanation: [One panel, three interfaces](../rust/concepts/three-doors.md)
- How-to: [Give clients scoped access](../rust/integrations/access.md)
- Testing: [Test the MCP server](../rust/testing/mcp.md)
