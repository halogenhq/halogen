---
title: Connect an MCP client
description: Connect an assistant to a panel over Streamable HTTP, choose a credential and check access with a read-only request.
type: how-to
related:
  - shared/mcp-tools
  - integrations/access
  - integrations/oauth
prerequisites:
  - concepts/three-doors
---

Connect an assistant to a panel to look up records as yourself. Start with a read-only grant on one resource, then verify that the assistant can see the records you expect.

The application must [enable the MCP server](../rust/integrations/mcp-server.md). The panel endpoint and its tools are stable at 1.0. For local work on application code, use the separate [coding agent tools](../rust/getting-started/coding-agents.md).

## Find the endpoint

Open **AI access** in your panel account and copy the MCP URL. A panel at `https://shop.example.com/admin` serves MCP at `https://shop.example.com/admin/mcp`.

To work inside a tenant, use its URL, for example `https://shop.example.com/admin/north-shop/mcp`. You must belong to that tenant. The panel endpoint alone doesn't list tenant-owned records.

## Choose how the client signs in

Use [OAuth](../rust/integrations/oauth.md) when both sides support it. Sign in to the panel in your browser. Check the client name, requested resources and scopes before approving. A client that needs another scope can request consent again.

For a client that accepts a custom header, create a [personal access token](../rust/integrations/access.md) for the resources you need. Store the token in the client's credential store or environment. Set its authorization header to the following value, replacing the placeholder with the token.

```text
Bearer <token>
```

Keep credentials out of project files. Give each person their own connection so the panel applies the right policies and attributes each write to its caller.

## Add the server to the client

Choose a remote MCP server with Streamable HTTP. Enter the endpoint, choose the sign-in method and connect. Check connectivity from the machine that runs the client.

| Where the client runs | What to check |
|---|---|
| Hosted assistant such as Claude or ChatGPT | The workspace allows a custom connector and the service can reach the HTTPS URL. Complete the browser consent flow. |
| Terminal client such as Claude Code | The running process can reach the panel and read any configured credential. |
| Editor such as VS Code | If the extension runs remotely, the container or remote workspace needs network access to the panel. |

## Check a read

Ask the assistant to describe the resources it can read. It should call `describe-resources`. If it lists `orders`, ask for the first ten orders. The arguments to `list-records` look like this.

```json
{ "resource": "orders", "per_page": 10 }
```

Compare the result with the orders visible to you in the same tenant. An omitted resource can mean the panel closed it, your credential excludes it or your policy denies access. An empty list means the query returned no visible records.

## Check a confirmation

If your work needs an action that requires confirmation, try it on a test record and decline the prompt. Verify that the record didn't change. A client that supports URL elicitation alone can send you to the panel to review the action there.

The panel requires your answer even if the client automatically approves tool calls. Without a supported way to ask, the operation stops.

## Troubleshoot

| Symptom | Next step |
|---|---|
| HTTP `401` | Check the bearer header or reconnect an expired or revoked credential. |
| HTTP `403` with `insufficient_scope` | Review the named scope and grant it only if the task requires it. Your policies still apply. |
| HTTP `404` under a tenant | Check the tenant segment and your membership. |
| Missing write tools | Check the resource declaration and credential scopes. |
| `confirmation_unavailable` | Check support for MCP 2026-07-28 and elicitation, or complete the operation in the panel. |
| Timeout | Check that the client can reach the URL from its execution host. |

When you disconnect permanently, revoke the credential in **AI access**. Revoke it immediately if its secret may have leaked.

## See also

- Reference | [MCP tools, results and confirmation](mcp-tools.md)
- Explanation | [One panel, three interfaces](../rust/concepts/three-doors.md)
- Testing | [Test the MCP server](../rust/testing/mcp.md)
