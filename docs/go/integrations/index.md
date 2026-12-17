---
title: APIs and AI
description: Open a Go panel's resources to MCP clients, the in-panel assistant and scripts, under each resource's declarations, credential scopes and user policies.
type: explanation
related:
  - concepts/three-doors
  - integrations/resource-access
  - integrations/mcp-server
  - integrations/assistant
  - integrations/http-api
prerequisites:
  - concepts/authorization
---

Shop opens the same resources to its team's browsers, to AI clients, to the assistant inside the panel and to scripts. Choose the interface, then what it opens and who holds a credential for it.

## Interfaces and access

| Interface | Caller | Configuration |
|---|---|---|
| Panel pages | A signed-in user in the browser | Resource and page registration |
| Assistant | A model, for the signed-in user beside it | `Assistant`, a provider in the environment, and each resource's `AI` function |
| MCP | An AI client, for its user | `MCP` and each resource's `AI` function |
| HTTP API | A script, for its user | `API` and each resource's `API` function |

Every operation needs the resource's declaration, the credential's grant and the user's policy together. A token's grant holds `read`, `write`, `delete` and `actions`, each over every resource or some. The assistant holds no token and acts in the user's session. None of them widens what the user may do.

## Writes and accountability

Every interface writes through the resource's validation, scoped record lookup, transaction, hooks and write events, and a version guards a write against values that changed since. Over MCP, a destructive operation asks the client's user first. In the assistant, every write waits for its user's approval.

The activity log names the person and the interface: “via the assistant”, the AI client's name, or “via the API”. Creating a token, a consent, a scope's step-up and a revocation emit security events, which never hold a secret.

## Why it works this way

One policy path lets a resource's rule protect every interface. Models get described tools rather than code to run, and one `AI` function rules what both AI interfaces reach. Scripts get explicit request and response contracts. The assistant joins the model to the person who approves its writes.

Read [One panel, three interfaces](../concepts/three-doors.md) for the boundary, and [Policies and record scopes](../concepts/authorization.md) before you open an operation.

## Guides

- [Give clients scoped access](access.md)
- [Connect clients with OAuth](oauth.md)
- [Let an identity provider grant access](enterprise.md)
- [Choose what each resource opens to AI](resource-access.md)
- [Serve an MCP server](mcp-server.md)
- [Serve an HTTP API](http-api.md)
- [Add the in-panel assistant](assistant.md)
- [Save and share the assistant's screens](screens.md)
- [Choose the assistant's provider](providers.md)

## Reference

- [AI tools](../../shared/ai-tools.md)
- [HTTP API](../../shared/http-api.md)

## See also

- How-to | [Connect a client](../../shared/connect-clients.md)
- Testing | [Test the MCP server](../testing/mcp.md)
- Testing | [Test the HTTP API](../testing/http-api.md)
- Testing | [Test the assistant](../testing/assistant.md)
