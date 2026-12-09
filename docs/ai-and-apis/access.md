---
title: Give AI clients access
description: Let users create personal access tokens with scopes, narrowed to some resources and an expiry, for AI clients and scripts that sign in as them.
type: how-to
related:
  - ai-and-apis/oauth
  - ai-and-apis/mcp-server
  - users-and-access/profile
  - testing/ai-and-api
prerequisites:
  - ai-and-apis
roadmap: [P54]
---

Let a member of the team give Claude Code, a CI job or a script a token that reads the orders as them, for 30 days, and nothing more.

Before you start: read [AI and APIs](index.md) for the access check every call runs. A token signs in to the panel's [MCP server](mcp-server.md) and its [HTTP API](http-api.md).

## Know the scopes

A credential carries scopes, which narrow what its user may do and never widen it:

| Scope | Allows | On the wire |
|---|---|---|
| `Scope::Read` | Describe, list, read and search | `read` |
| `Scope::Write` | Create and update | `write` |
| `Scope::Delete` | Delete | `delete` |
| `Scope::Actions` | Run actions | `actions` |

`halogen::ai::Scope` holds them. Narrowed to one resource, a scope is written with the resource's slug, as `read:orders`. There's no wildcard: a grant of every resource lists the four scopes alone.

A call runs only when the resource lets the door reach it, the grant holds the scope, and the policy method the panel would call for the same operation allows the user, per record where the panel checks per record. A member of the staff whose token holds every scope still can't delete an order, because `OrderPolicy::delete` lets only admins.

## Keep the tokens

`laravel halogen:install --ai` writes the tokens' model, marked `#[halogen::access_token(user = User)]`, and the migration of its table, `halogen_access_tokens`:

| Column | Holds |
|---|---|
| `id` | A ULID, part of the token's text |
| `user_id` | The user's key; the token is deleted with the user |
| `name` | What the user called it, such as "Claude Code" |
| `token_hash` | The SHA-256 of the token's secret part, in hex |
| `scopes` | The grant: its scopes and the resources they cover |
| `expires_at` | When it stops working |
| `last_used_at` | Its last use, written at most once a minute |
| `revoked_at` | When it was revoked |
| `created_at` | When it was created |

The table is indexed on `token_hash` and on `user_id` with `created_at`. The macro implements the token store's queries for the model, so the `halogen` crate needs no database driver.

## Let users create tokens

The account page's **AI access** section is a built-in component, `AiAccess::new()`, which `make:halogen-page --profile` places in the [profile page](../users-and-access/profile.md) it writes. It lists the user's tokens, with their name, scopes, resources, creation, last use and expiry, and the clients they connected through [OAuth](oauth.md), each with **Revoke**.

**New token** opens a modal:

- a name;
- the scopes as checkboxes, **Read** ticked and the others not, offering only the scopes that some resource the user reaches allows, so a user who may only read sees **Read** alone;
- the resources, all of them by default, or a chosen set of those the user reaches;
- an expiry of 7, 30 or 90 days. Every token expires.

Creating a token asks the user to [confirm their password](../users-and-access/password-confirmation.md) if they haven't recently, then resumes. The modal shows the token once, with a copy button and the panel's MCP URL. The response is `Cache-Control: no-store` and kept out of the browser's history, and the panel never stores or logs the token's text: closing the modal is the last time anyone sees it.

A request for a scope or a resource the modal didn't offer, forged or replayed, is refused.

## Set the token's prefix and lifetime

A token reads `{prefix}{id}{secret}{checksum}`: the prefix, the row's ID, 40 random characters, and a CRC32 of both. A secret scanner can match the prefix and check the checksum offline, without calling the panel, so a token pasted into a commit can be caught. The panel reads the ID, loads the row, and compares the hash of the secret in constant time.

`Mcp::token_prefix` sets the prefix, `halogen_` unless set, and `Mcp::max_token_lifetime` caps the expiry the modal offers, 90 days unless set:

```rust,ignore {title="src/admin/mod.rs"}
use halogen::Panel;
use halogen::mcp::Mcp;
use halogen_react::React;
use laravel::time::ToSpan;

use crate::admin::resources::{OrderResource, ProductResource};
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .resource::<OrderResource>()
        .resource::<ProductResource>()
        .mcp(
            Mcp::new()
                .token_prefix("shop_")
                .max_token_lifetime(30.days()),
        )
}
```

## Use a token

A client sends the token as a bearer credential:

```text
Authorization: Bearer shop_01JF8Z7W2M3K4Q5R6S7T8V9W0X...
```

A request with no credential, or with an expired or revoked token, gets `401` with a challenge that names where the panel describes its authorization, never a redirect to the login page:

```text
WWW-Authenticate: Bearer resource_metadata="https://shop.example.com/.well-known/oauth-protected-resource/admin/mcp", scope="read"
```

A token that lacks a scope gets `403` with `error="insufficient_scope"` and the scope it needs. A client starts with `read`, and a write it then attempts names `write`: the user creates a new token with it, or consents to the wider scope through OAuth.

## Revoke a token

**Revoke** on the account page ends a token at once: its next call gets `401`. An admin sees and revokes another user's tokens and connected clients from that user's View page, when the user resource's policy allows `revoke_ai_access`:

```rust,ignore {title="src/policies/user.rs"}
use laravel::auth::policy;

use crate::models::User;

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    /// Admins end any colleague's tokens, such as a forgotten one of someone who left.
    pub fn revoke_ai_access(user: &User, _member: &User) -> bool {
        user.is_admin()
    }
}
```

`halogen:prune` deletes the tokens that expired more than a day ago.

## Know what's logged

Each of these is a [security event](../production/security.md), with the actor and the token or client: `AccessTokenCreated`, `AccessTokenRevoked`, `AiClientAuthorized`, `AiClientRevoked`, `AiScopeElevated` and `AiGrantRefused`. A write made with a token is logged as the user's, with the client it came through, so an order's timeline reads **Sam Rivera via Claude Code**.

## Test with a token

`app.halogen().access_token(&user)` creates a token for a test and returns its text for the `Authorization` header:

```rust,ignore {title="tests/mcp.rs"}
let token = app
    .halogen()
    .access_token(&staff)
    .scopes([Scope::Read])
    .only::<OrderResource>()
    .expires_in(30.days())
    .create()
    .await?;
```

[Test the MCP server, the API and the assistant](../testing/ai-and-api.md) covers the assertions.

## See also

- Guide: [Connect AI clients with OAuth](oauth.md)
- Guide: [Serve an MCP server](mcp-server.md)
- Reference: [Profile and account page](../users-and-access/profile.md)
- Testing: [Test the MCP server, the API and the assistant](../testing/ai-and-api.md)
