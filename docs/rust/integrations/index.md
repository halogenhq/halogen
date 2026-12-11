---
title: APIs and AI
description: Use MCP, the in-panel assistant and the HTTP API under the resource’s exposure rules, credential scopes and user policies.
type: explanation
related:
  - concepts/three-doors
  - integrations/access
  - integrations/mcp-server
  - integrations/http-api
  - integrations/assistant
prerequisites:
  - concepts/authorization
---

Shop can expose the same resources to browser users, MCP clients, scripts and an in-panel assistant. Choose the interface, then restrict its operations and credentials.

## Interfaces and access

| Interface | Caller | Configuration |
|---|---|---|
| Panel pages | Signed-in browser user | Resource and page registration |
| MCP | Connected client acting as a user | `Panel::mcp` and resource MCP exposure |
| HTTP API | Bearer-authenticated client | `Panel::api` and resource API exposure |
| Assistant | Signed-in panel user | Application provider and assistant settings |

Every operation requires resource exposure, a credential grant and the user's policy together. Grants contain `read`, `write`, `delete` and `actions`, optionally restricted to resources. None can expand the user's authority.

## Writes and accountability

The interfaces reuse resource validation, scoped record lookup, transactions, hooks and write events. Version checks protect writes based on older values. Destructive MCP operations require confirmation; the assistant requests approval before writing.

The activity log identifies both the person and interface. Token creation, consent, scope elevation and revocation produce security events without exposing credential secrets.

## Why it works this way

One policy path lets a resource's access rule protect all interfaces. MCP gives clients described tools rather than code execution. The HTTP API gives scripts explicit request and response contracts. The assistant uses those resource tools with the signed-in user's access.

Read [One panel, three interfaces](../concepts/three-doors.md) for the boundary and [Policies and record scopes](../concepts/authorization.md) before exposing operations.

## Guides

- [Give clients scoped access](access.md)
- [Connect clients with OAuth](oauth.md)
- [Let an identity provider grant access](enterprise.md)
- [Serve an MCP server](mcp-server.md)
- [Serve an HTTP API](http-api.md)
- [Add the in-panel assistant](assistant.md)

## Reference

- [MCP tools](../../shared/mcp-tools.md)
- [HTTP API](../../shared/http-api.md)

## See also

- How-to: [Connect a client](../../shared/connect-clients.md)
- Testing: [Test MCP](../testing/mcp.md)
- Testing: [Test the HTTP API](../testing/mcp.md#call-the-http-api)
- Testing: [Test the assistant](../testing/mcp.md#script-the-assistant)
