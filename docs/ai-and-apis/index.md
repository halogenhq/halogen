---
title: AI and APIs
description: The doors beside the panel's pages, MCP, the assistant and the HTTP API, and the one access check that every door runs.
type: concept
related:
  - core-concepts/three-doors
  - ai-and-apis/mcp-server
  - ai-and-apis/access
  - ai-and-apis/http-api
  - ai-and-apis/assistant
prerequisites:
  - core-concepts/authorization
roadmap: [P55]
---

AI clients, the panel's assistant and HTTP integrations reach the shop through the same resource handlers as its pages. An order's policy, validation and transaction apply whichever door a caller uses.

## The doors share the resource's rules

| Door | Caller | Panel method |
|---|---|---|
| MCP server | Claude, ChatGPT, VS Code and other AI clients | `mcp(Mcp::new())` |
| Assistant | A signed-in user chatting beside a page | `assistant(Assistant::new())` |
| HTTP API | Scripts and integrations | `api(Api::new())` |

For example, expose Shop's resources through MCP:

```rust,ignore {title="src/admin/mod.rs"}
use halogen::Panel;
use halogen::mcp::Mcp;
use halogen_react::React;

use crate::admin::resources::{OrderResource, ProductResource};
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .resource::<OrderResource>()
        .resource::<ProductResource>()
        .mcp(Mcp::new())
}
```

A call runs the resource's query scope, projection, validation, transaction, hooks and write events. The activity log records writes through every door.

## Access is an intersection

A call needs all three:

1. The resource exposes that operation through `McpAccess` or `ApiAccess`.
2. The credential grants the required scope: `read`, `write`, `delete` or `actions`, optionally narrowed to resources.
3. The user's policy permits it, per record where the panel checks per record.

MCP reads by default and opts into writes and actions. The HTTP API exposes nothing by default. The assistant uses MCP's resource exposure with all four scopes, under the signed-in user's policies.

A read-only token can't delete an order, even for an admin. A staff token with `delete` can't either, because `OrderPolicy` reserves deletion for admins. Fields hidden with `visible_to` stay hidden, and `without_fields` can withhold a field from a door for every user. Password and encrypted values never leave the server.

## Writes keep their checks and origin

MCP requires the user's confirmation for deletes and actions marked destructive or requiring confirmation. The answer is bound to the user and the call's arguments, valid for five minutes. The assistant asks before every write. The HTTP API uses version preconditions for updates, deletes and actions requiring a version.

The activity log records the caller's origin, such as **Olivia Martin via Claude**. Token creation, consent, scope elevation and revocation dispatch security events. Rate limits apply per credential and user, with a smaller budget for writes.

## Why it works this way

Sharing handlers keeps a policy fix effective across all doors. MCP offers eight generic resource tools and a composed-view tool; `describe-resources` supplies each resource's shape when a model needs it. Results mark record content as untrusted data. No tool executes SQL, code or a URL supplied by a model. [One panel, three doors](../core-concepts/three-doors.md) explains the shared handlers.

## Guides

- [Give AI clients access](access.md): personal access tokens, scopes and revoking.
- [Connect AI clients with OAuth](oauth.md): the authorization server, consent and PKCE.
- [Let your identity provider grant access](enterprise.md): enterprise-managed authorization.
- [Serve an MCP server](mcp-server.md): `Panel::mcp`, per-resource access, hidden fields, actions, limits.
- [Connect Claude, ChatGPT and VS Code](connect-clients.md): step by step per client.
- [Add the in-panel assistant](assistant.md): the provider, budgets, context and approvals.
- [Serve an HTTP API](http-api.md): `Panel::api`, per-resource exposure, API-only panels.

## Reference

- [MCP tools](mcp-tools.md)
- [HTTP API reference](http-api-reference.md)
- [Test the MCP server, the API and the assistant](../testing/ai-and-api.md)
