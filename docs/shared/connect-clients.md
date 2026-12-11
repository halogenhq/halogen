---
title: "Connect an MCP client"
description: Connect an MCP client to a panel endpoint using individual OAuth consent or a scoped bearer token.
type: how-to
related:
  - shared/mcp-tools
  - integrations/access
  - integrations/oauth
prerequisites:
  - concepts/three-doors
roadmap: [P55]
---

Connect an MCP client to the panel's HTTP endpoint so its tools act with your identity and the access you grant.

Before connecting, configure the [MCP server](../rust/integrations/mcp-server.md) and choose the exposed resources. Use an address reachable from the environment where the client runs. A hosted client needs reachable HTTPS; a local client can reach an endpoint available to its machine or container.

## Find the endpoint

The endpoint is the panel URL followed by `/mcp`, for example `https://shop.example.com/admin/mcp`. A tenant endpoint includes its segment, such as `https://shop.example.com/admin/north-shop/mcp`. The account's AI-access section provides the corresponding address.

## Choose authentication

Use [OAuth](../rust/integrations/oauth.md) when the panel and client support browser sign-in and scoped consent. Each person signs in as themselves and approves the requested operations. A client can request wider consent when an operation needs an additional scope.

For clients accepting authorization headers, create a [personal token](../rust/integrations/access.md). Begin with read access and the resources you need. Configure the full header value `Bearer <token>`. Keep its secret in the client's credential store or environment, outside committed project files.

A fixed shared credential makes all callers act as its owner. Separate credentials preserve individual policy checks and audit identity.

## Add the remote server

In the client's MCP server configuration, select a remote HTTP connection and enter the endpoint. Choose its OAuth connection flow or supply the bearer header. Configuration formats differ by client; use the client's maintained instructions rather than copying one client's keys into another.

| Client environment | Check |
|---|---|
| Hosted assistant | The service can reach the HTTPS endpoint and workspace policy permits custom servers |
| Local terminal client | The process environment has the credential and network access |
| Editor or remote workspace | The extension's execution host, including its container, can reach the endpoint |

Complete the browser consent flow for OAuth. Review the displayed resource set and scopes before approving. Client approval preferences don't replace the server's confirmation of destructive operations.

## Verify a read

Ask the client to describe the reachable resources. It should call `describe-resources`; then request a small page of orders through `list-records`. The tool arguments are:

```json
{ "resource": "orders", "per_page": 10 }
```

A resource absent from the result can be outside the credential's grant, excluded from MCP exposure or unavailable under policy. Empty records don't imply the client can read another tenant.

## Verify confirmation

Use a non-production record to check an exposed destructive operation. The server must request confirmation before execution. Declining must leave the record intact. Clients with form elicitation retry with signed state after acceptance; other supported clients open the panel's confirmation URL.

## Troubleshoot connection failures

| Symptom | Check |
|---|---|
| HTTP 401 | Header format, token expiry or revocation, or expired OAuth connection |
| HTTP 403 with insufficient scope | Obtain the required grant; resource policies still apply |
| No write tools | Credential scopes and resource exposure |
| Connection timeout | Reachability from the client's actual host, HTTPS and firewall |
| Confirmation unavailable | Client elicitation or panel-link support |

Revoke credentials from AI access when a client is disconnected permanently or a secret is exposed. A connection check shouldn't require broadening a grant beyond the intended task.

## See also

- Reference: [MCP tools and confirmation](mcp-tools.md)
- How-to: [Manage access](../rust/integrations/access.md)
- How-to: [Configure OAuth](../rust/integrations/oauth.md)
- Testing: [Test MCP](../rust/testing/mcp.md)
