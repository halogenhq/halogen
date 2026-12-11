---
title: AI and APIs
description: Use MCP, the in-panel assistant and the HTTP API under the resource’s exposure rules, credential scopes and user policies.
type: explanation
related:
  - concepts/three-doors
  - integrations/mcp-server
  - integrations/access
  - integrations/http-api
  - integrations/assistant
prerequisites:
  - concepts/authorization
roadmap: [P55]
---

AI clients and scripts can work with Shop's resources through MCP, the in-panel assistant and the HTTP API. These interfaces use the resource's rules for reading and writing records, so a caller's credentials cannot bypass a policy.

## The resource behind each door

```text
AI client ── MCP ────────┐
Panel user ─ Assistant ─┼── Resource ── Scoped records
Script ───── HTTP API ──┘
```

Each door reaches the same resource query, projection, validation, transaction, hooks and write events. Enable the interface on the panel, then choose which resource operations it exposes. For example, register orders and products with MCP:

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

## Access to an operation

A call requires three permissions together: the resource exposes the operation, the credential grants its scope, and the user's policy allows it. The scopes are `read`, `write`, `delete` and `actions`, optionally restricted to named resources.

`McpAccess` permits reads by default and opens writes and actions individually. `ApiAccess` exposes nothing by default. The assistant uses MCP exposure with all four scopes, constrained by the signed-in user's policies.

A read-only admin token cannot delete an order. A staff token with `delete` cannot delete one either, because Shop reserves that ability for admins. Field visibility still applies; `without_fields` excludes fields from an interface for every user. Password and encrypted values stay on the server.

## Confirmation and accountability

MCP requires confirmation for deletes and actions marked destructive or requiring confirmation. The signed answer binds the user and arguments for five minutes. The assistant asks before every write. HTTP updates, deletes and versioned actions require the record's current version.

Writes carry their origin into the activity log, such as **Olivia Martin via Claude**. Credential creation, consent, scope elevation and revocation dispatch security events. Rate limits apply per credential and user, with a smaller allowance for writes.

## Why it works this way

Shared handlers let one policy or validation fix protect every interface. MCP's eight resource tools discover resource shapes through `describe-resources`; `render-view` composes screens from a declared catalog. Results mark record content as untrusted data. Models cannot execute supplied SQL, code or arbitrary URLs. [One panel, three doors](../concepts/three-doors.md) explains the design.

## Guides

- [Give AI clients access](access.md): scoped personal access tokens and revocation.
- [Connect AI clients with OAuth](oauth.md): browser sign-in and consent.
- [Let your identity provider grant access](enterprise.md): enterprise-managed authorization.
- [Serve an MCP server](mcp-server.md): resource exposure and limits.
- [Connect Claude, ChatGPT and VS Code](../../shared/connect-clients.md): client configuration.
- [Add the in-panel assistant](assistant.md): providers, context and approvals.
- [Serve an HTTP API](http-api.md): resource endpoints and panels without pages.

## Reference

- [MCP tools](../testing/mcp.md): inputs, results and confirmation.
- [HTTP API reference](../../shared/http-api.md): endpoints, preconditions and errors.
- [Test the MCP server, the API and the assistant](../testing/mcp.md): test clients and provider fakes.
