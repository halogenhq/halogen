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

A panel's pages aren't the only way into its records. An admin can ask Claude which orders have waited longest, a warehouse script can ship a batch over HTTP, and a member of the staff can ask the panel's own assistant to draft a product's description. Halogen gives each of these a door into the same handlers the pages run, so every rule you wrote for the pages holds for them too.

## Three doors, one set of handlers

| Door | Who uses it | Turned on by |
|---|---|---|
| [MCP server](mcp-server.md) | AI clients such as Claude, ChatGPT and VS Code | `Panel::mcp(Mcp::new())` |
| [Assistant](assistant.md) | The panel's users, in a chat beside the page | `Panel::assistant(Assistant::new())` and a provider key |
| [HTTP API](http-api.md) | Scripts, integrations and other services | `Panel::api(Api::new())` |

A call through any door runs the resource's query scope, its projection, its form's validation, its transaction and hooks, its write events and its activity log. None of them is a second implementation that could drift from the pages: a policy you tighten, or a field you hide with `visible_to`, holds for all three the moment you deploy it.

```rust,ignore {title="src/admin/mod.rs"}
use halogen::Panel;
use halogen::mcp::Mcp;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .resource::<OrderResource>()
        .resource::<ProductResource>()
        .mcp(Mcp::new())
}
```

## One access check

What a call may do is the intersection of three things, and nothing widens it:

1. **The user's policies.** An AI client and a script always act as a user of the panel, never as a service account, and the same policy methods run as on the pages.
2. **The credential's grant.** A [personal access token](access.md) or an [OAuth](oauth.md) token carries scopes, `read`, `write`, `delete` and `actions`, optionally narrowed to some resources. A grant narrows what the user may do.
3. **The resource's exposure.** Each resource says what each door reaches: `McpAccess` for AI clients, which reads by default and opts into writes one by one, and `ApiAccess` for the HTTP API, which exposes nothing by default.

A member of the staff whose token reads orders still can't delete one, because `OrderPolicy` lets only admins delete. An admin whose token is read-only can't either, because the grant lacks `delete`.

Fields follow the same rule. A list returns the table's projection and a read the View page's, narrowed by `visible_to`, and `without_fields` keeps a field that the user may see away from a door. `PasswordHash` and `Encrypted` values never leave the server.

## Destructive work asks the user

A delete, and an action that asks for confirmation or is marked destructive, doesn't run on an AI client's first call. The MCP server answers with a question that names what will change, such as **Delete 3 orders: #10263, #10264, #10270?**, and runs only when the user accepts it, with the same arguments, within five minutes. A consent screen or a token's scope is never that confirmation. The assistant shows the panel's own confirmation modal, and the HTTP API asks for the record's version before it writes.

## Every write keeps its origin

The write events carry where a call came from, the panel, an MCP client or the assistant, and the activity log shows it: a timeline reads **Olivia Martin via Claude**. Creating a token, a consent, a step-up to a wider scope and a revocation are security events. Calls are rate-limited per credential and per user, with a smaller budget for writes.

## Why it works this way

Filament has no MCP server or HTTP API in core: community plugins add them, with rules of their own beside the panel's. Halogen's doors run the panel's own handlers, so the security review of the panel covers them, and a fix lands everywhere at once. Tools are generic, eight of them whatever the panel's size, because models choose worse among dozens of per-resource tools. Record content comes back marked as untrusted data, never as instructions, and no tool runs SQL, code or a URL that a model writes.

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
