---
title: Give clients scoped access
description: Create scoped personal access tokens for AI clients, choose their lifetime and resources, and revoke them from the account page.
type: how-to
related:
  - integrations/oauth
  - integrations/mcp-server
  - users-and-access/profile
  - testing/mcp
prerequisites:
  - integrations
---

Create a personal access token limited to the resources and operations a client needs. Read [APIs and AI](index.md) for how exposure, credential grants and user policies intersect.

## Register the token store

Run `laravel halogen:install --ai`, apply its migrations and register the generated model:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen::ai::Mcp;
use halogen_react::React;
use laravel::time::ToSpan;

use crate::admin::resources::{OrderResource, ProductResource};
use crate::models::{AccessToken, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .access_tokens::<AccessToken>()
        .resource::<OrderResource>()
        .resource::<ProductResource>()
        .mcp(
            Mcp::new()
                .token_prefix("shop_")
                .max_token_lifetime(30.days()),
        )
}
# fn main() {}
```

`Mcp::token_prefix` defaults to `halogen_`; `max_token_lifetime` defaults to 90 days. The example caps tokens at 30 days. Each token expires even when its user selects no shorter lifetime.

The model implements `AccessTokenStore` through the macro:

```rust,standalone_crate {title="src/models/access_token.rs"}
# use app::*;
use halogen::ai::Grant;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

use crate::models::User;

/// A team member's personal access token, with which an AI client such as Claude Code acts as them,
/// within the token's grant and never beyond their own policies.
#[model(table = "halogen_access_tokens")]
#[halogen::access_token(user = User)]
pub struct AccessToken {
    pub id: Ulid,
    pub user_id: i64,
    pub name: String,
    #[serde(skip)]
    pub token_hash: String,
    pub scopes: Json<Grant>,
    pub expires_at: Timestamp,
    pub last_used_at: Option<Timestamp>,
    pub revoked_at: Option<Timestamp>,
    pub created_at: Timestamp,
}
# fn main() {}
```

The table stores the secret's SHA-256 hash, grant, owner and lifecycle timestamps. Plaintext is returned only at creation. Last-use writes are limited to once a minute. Deleting the user removes their tokens.

## Choose the scopes

| Scope | Operation |
|---|---|
| `Scope::Read` | Describe, list, read and search |
| `Scope::Write` | Create and update |
| `Scope::Delete` | Delete |
| `Scope::Actions` | Run actions |

Construct a resource-limited grant:

```rust,standalone_crate {title="src/admin/ai_access.rs"}
use halogen::ai::{Grant, Scope};

pub fn read_orders() -> Grant {
    Grant::new([Scope::Read]).only(["orders", "products"])
}
# fn main() {}
```

This produces `read:orders` and `read:products`. Bare `read` covers all resources; there is no wildcard syntax. `halogen::ai::can` checks exposure first, grant second and policy third. Its decision distinguishes a closed operation, insufficient scope and policy denial.

## Offer tokens on the account page [#let-users-create-tokens]

Place `halogen::form::AiAccess::new()` on the signed-in user's profile or account schema page. The profile generator includes it. It lists tokens and OAuth clients when their stores are configured.

**New token** asks for a name, scope, resources and expiry. Scope and lifetime choices are checked again on submission; forged choices return `422`. Creation requires recent password confirmation and shows the credential once with a copy button. The response uses `Cache-Control: no-store`.

The secret must not enter logs, URLs or browser storage. Closing the modal discards its displayed copy. Resource exposure and policies still restrict every later call.

## Send the bearer credential

Clients send the token in the authorization header:

```text
Authorization: Bearer shop_01JF8Z7W2M3K4Q5R6S7T8V9W0X...
```

The format includes a prefix, ULID, random secret and checksum. Parsing from the end keeps existing tokens usable after a prefix change. Malformed tokens are rejected before lookup; valid-shaped tokens use a constant-time hash comparison.

Missing, expired and revoked tokens receive an authentication challenge rather than a login redirect:

```text
WWW-Authenticate: Bearer resource_metadata="https://shop.example.com/.well-known/oauth-protected-resource/admin/mcp", scope="read"
```

A scope refusal uses `403` and `insufficient_scope`. Create another personal token to widen its grant; OAuth clients request additional consent. [Connect clients](../../shared/connect-clients.md) covers client configuration.

## Revoke a token

**Revoke** invalidates a credential for its next request. A user resource can also expose revocation of another member's credentials when its policy allows both record viewing and `revoke_ai_access`:

```rust,standalone_crate {title="src/policies/user.rs"}
# use app::*;
use crate::models::User;

pub struct UserPolicy;

impl UserPolicy {
    /// Admins end any colleague's tokens, such as a forgotten one of someone who left.
    pub fn revoke_ai_access(user: &User, _member: &User) -> bool {
        user.is_admin()
    }
}
# fn main() {}
```

That record page offers revocation without token creation. Its `access-tokens` and `ai-clients` record-page slugs are reserved. `halogen:prune` removes credentials expired or revoked more than a day ago.

## Test token authentication

The test builder `app.halogen().access_token(&user)` creates credentials with explicit scopes, resource limits and expiry. Exercise denial as well as success, including policy changes after creation. [MCP testing](../testing/mcp.md) covers credential and tool assertions.

## See also

- How-to: [Connect clients with OAuth](oauth.md)
- How-to: [Serve an MCP server](mcp-server.md)
- Reference: [Policy methods](../users-and-access/policies.md)
- Explanation: [Security boundaries](../concepts/security.md)
