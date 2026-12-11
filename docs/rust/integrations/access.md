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

This produces `read:orders` and `read:products`. Bare `read` covers all resources; there is no wildcard syntax.

## How a grant meets the policies

An operation from a client runs only when three checks allow it: the resource exposes it to the client, the credential's grant covers it, and the user's own policy permits it. `halogen::ai::can` checks them in that order. Its decision tells a closed operation, an insufficient scope and a policy denial apart.

Record checks still apply after the grant: resource and tenant scopes resolve the record, and its ability decides. A grant can narrow what the user may do but never widen it, so a token with `Scope::Delete` held by a user whose policy denies deletion deletes nothing.

Users manage their own grants on their account page. Another user's grants belong to the `revoke_ai_access` ability of the [user's policy](../users-and-access/policies.md#resource-abilities), which is denied unless your policy allows it.

## Offer tokens on the account page [#let-users-create-tokens]

Place `AiAccess` among the components of the signed-in user's [profile](../users-and-access/profile.md) or another account schema page:

```rust,standalone_crate {title="src/admin/pages/profile.rs"}
# use app::*;
# use app::admin::pages::Profile;
use halogen::form::AiAccess;
use halogen::form::{Form, TextInput};

fn components(form: Form<Profile>) -> Form<Profile> {
    form.components((
        TextInput::new(Profile::name).required().max_length(255),
        TextInput::new(Profile::email)
            .email()
            .required()
            .max_length(255),
        AiAccess::new(),
    ))
}
# fn main() {}
```

The profile generator includes it. A registered token store supplies the personal tokens and the OAuth store the connected clients. Each token shows its creation, last use and expiry, with a **Revoke** control.

**New token** asks for a name, scope, resources and expiry. The dialog offers only the resources and scopes the user may access. Expiry is required, with 7, 30 or 90 day choices bounded by `Mcp::max_token_lifetime`. Scope and lifetime choices are checked again on submission; forged choices return `422`. Creation requires recent password confirmation and shows the credential once with a copy button. The response uses `Cache-Control: no-store`.

The secret must not enter logs, URLs or browser storage, and stored secrets stay out of the page's serialized values. Closing the modal discards its displayed copy. Resource exposure and policies still restrict every later call.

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

## Follow token and client events

Each grant and revocation dispatches an event, which logs through tracing before listeners run, as the [security events](../reference/events.md#security-events) do. The events carry grant metadata, never a token's secret. A refused grant names its issuer and reason without the assertion. An event with an actor can enter the [activity log](../resources/activity-log.md) without a record.

| Event | Dispatched when | Payload beyond `panel: String` | Level |
|---|---|---|---|
| `AccessTokenCreated` | A user creates a personal token | `actor: Value`, `token: String`, `name: String`, `grant: Grant`, `expires_at: Timestamp` | `info` |
| `AccessTokenRevoked` | A user or administrator revokes a token | `actor: Value`, `user: Value`, `token: String` | `info` |
| `AiClientAuthorized` | Consent or an identity provider grants client access | `actor: Value`, `client: String`, `grant: Grant`, `issuer: Option<String>` | `info` |
| `AiClientRevoked` | A user or administrator revokes client access and its tokens | `actor: Value`, `user: Value`, `client: String` | `info` |
| `AiScopeElevated` | A user grants additional scopes | `actor: Value`, `client: String`, `added: Grant` | `info` |
| `AiGrantRefused` | An identity-provider grant is refused | `issuer: Option<String>`, `client: String`, `reason: String`, `ip: String` | `warn` |

Assert them with `assert_security_event` under the event fake, as [Test the MCP server](../testing/mcp.md#create-an-access-token) does for a created token.

## Test token authentication

The test builder `app.halogen().access_token(&user)` creates credentials with explicit scopes, resource limits and expiry. Exercise denial as well as success, including policy changes after creation. [MCP testing](../testing/mcp.md) covers credential and tool assertions.

## See also

- How-to: [Connect clients with OAuth](oauth.md)
- How-to: [Serve an MCP server](mcp-server.md)
- Reference: [Policy methods](../users-and-access/policies.md)
- Explanation: [Security boundaries](../concepts/security.md)
