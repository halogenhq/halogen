---
title: "Connect an MCP client"
description: Connect Claude, ChatGPT, VS Code, Claude Code or another MCP client to a panel with OAuth consent or a scoped personal access token.
type: how-to
related:
  - shared/mcp-tools
  - integrations/access
  - integrations/oauth
prerequisites:
  - concepts/three-doors
roadmap: [P55]
---

Connect an MCP client to a panel, so that its tools act as you, within the access that you grant it and never beyond what you may do yourself.

Before you connect, turn on the panel's [MCP server](../rust/integrations/mcp-server.md) and choose what each resource opens. The client needs an address that it can reach: a hosted assistant reaches the panel over public HTTPS, and a local client reaches any address that its machine or container reaches. The server is experimental, outside 1.0's compatibility promise.

## Find the endpoint

The endpoint is the panel's URL followed by `/mcp`, such as `https://shop.example.com/admin/mcp`. A panel with tenants also answers under each tenant, such as `https://shop.example.com/admin/north-shop/mcp`, where the client reaches that tenant's records alone, and only when you belong to it. The AI access section of your account shows the panel's endpoint.

## Choose how the client signs in

Connect with [OAuth](../rust/integrations/oauth.md) when the panel and the client support it: you sign in to the panel in your browser and approve the client and the scopes it asks for on the consent page. The connection is made for the panel's endpoint, and its token works under each of your tenants' endpoints too. A client that later needs another scope asks for your consent again.

A client that takes an `Authorization` header connects with a [personal access token](../rust/integrations/access.md). Create one from your account with the read scope and the resources that the client needs, then give the client the whole header value, `Bearer <token>`. Keep the token in the client's credential store or its environment, never in a file that a repository holds.

Give each person their own credential. A credential that a team shares makes every call its owner's, so neither the policies nor the activity log tell who asked.

## Add the server to the client

Each client adds a remote MCP server in its own settings, and each words them differently, so follow the client's own instructions for a remote server over HTTP:

| Client | Runs | Signs in with |
|---|---|---|
| Claude, ChatGPT | On the service, as a connector of the app | OAuth |
| Claude Code | On your machine, in a terminal | OAuth, or the header |
| VS Code | In the editor or its remote workspace | OAuth, or the header |
| Another client | Where it runs | Whichever it supports |

A hosted assistant needs the panel reachable from its service, and its workspace may have to allow custom servers. A local client needs the credential in its own environment. An editor's extension runs on its execution host, which may be a container or a remote machine that must reach the endpoint itself.

## Check a read

Ask the client to describe what it reaches. It calls `describe-resources`, then reads a short page of orders with `list-records`:

```json
{ "resource": "orders", "per_page": 10 }
```

A resource that the answer leaves out is outside the credential's grant, closed to AI clients, or one that your policies don't let you read. A list that is empty under one tenant tells nothing about another's.

## Check a confirmation

On a record that doesn't matter, ask the client to delete it or to run an action that can't be undone. The server asks you to confirm first, in a form that the client shows and that names what changes, and nothing runs until you accept. Declining leaves the record as it was. A client that shows no form but opens links sends you to the panel's own confirmation instead, where the action runs once you confirm it there, and a client that does neither is refused. A client's own setting that approves its tools without asking never skips the server's confirmation.

## Troubleshoot

| Symptom | Check |
|---|---|
| HTTP `401` | The header's format, and whether the token or the OAuth connection expired or was revoked |
| HTTP `403` with `insufficient_scope` | The scope that the error names: grant it, and your policies still apply |
| HTTP `404` under a tenant | That you belong to the tenant in the endpoint |
| No write or action tools | The credential's scopes and what each resource opens |
| `confirmation_unavailable` | The client's support for MCP 2026-07-28 and its elicitation |
| A timeout | That the client's own host reaches the endpoint, over HTTPS when it is hosted |

Revoke a credential from your account's AI access when you disconnect a client for good, or when its secret may have leaked. A check of the connection never needs a wider grant than the task.

## See also

- Reference: [MCP tools, results and confirmation](mcp-tools.md)
- How-to: [Manage client access](../rust/integrations/access.md)
- How-to: [Connect clients with OAuth](../rust/integrations/oauth.md)
- Testing: [Test the MCP server](../rust/testing/mcp.md)
