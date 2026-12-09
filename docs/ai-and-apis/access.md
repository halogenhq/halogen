---
title: Give AI clients access
description: Create scoped personal access tokens for AI clients, choose their lifetime and resources, and revoke them from the account page.
type: how-to
related:
  - ai-and-apis/oauth
  - ai-and-apis/mcp-server
  - users-and-access/profile
  - testing/ai-and-api
prerequisites:
  - ai-and-apis
---

Give a team member a personal access token for an AI client or script, limited to the operations and resources it needs.

Before you start: [AI and APIs](index.md) explains the access check. Tokens authenticate requests to the panel's MCP resource server.

## Register the token store

Run `laravel halogen:install --ai` to generate the token model and migration. Register that model with `Panel::access_tokens`, and configure the token prefix and maximum lifetime on `Mcp`:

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

The example offers tokens lasting at most 30 days. The defaults are the prefix `halogen_` and a maximum lifetime of 90 days.

The generated model uses `#[halogen::access_token(user = User)]` to implement `halogen::ai::AccessTokenStore`:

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

The `halogen_access_tokens` table holds the token's ID, owner, name, grant, expiry, last use, revocation and creation times. It stores the secret's SHA-256 hash in `token_hash`, indexed for lookup. A second index covers `user_id` and `created_at`; deleting a user deletes their tokens. Last use is written at most once a minute.

## Choose the scopes

`halogen::ai::Scope` defines four operations:

| Scope | Wire value | Allows |
|---|---|---|
| `Scope::Read` | `read` | Describe, list, read and search |
| `Scope::Write` | `write` | Create and update |
| `Scope::Delete` | `delete` | Delete |
| `Scope::Actions` | `actions` | Run actions |

A `Grant` combines scopes. Use `only` to restrict them to resource slugs:

```rust,standalone_crate {title="src/admin/ai_access.rs"}
use halogen::ai::{Grant, Scope};

pub fn read_orders() -> Grant {
    Grant::new([Scope::Read]).only(["orders", "products"])
}
# fn main() {}
```

This grant contains `read:orders` and `read:products`. A bare scope such as `read` covers every resource; there is no wildcard syntax.

The shared `halogen::ai::can(&user, &grant, resource, access, operation, record)` check evaluates resource exposure, the grant and the policy, in that order. Its `Decision` is `Allowed`, `Closed`, `InsufficientScope` or `Denied`. Describe, list and search use `view_any`; create uses `create`; record operations use their corresponding ability. An action checks record visibility before its own authorization runs.

A grant cannot expand the user's access. Staff cannot delete an order with a `delete` token because Shop's `OrderPolicy::delete` permits only admins.

## Offer tokens on the account page [#let-users-create-tokens]

Place `halogen::form::AiAccess::new()` on the [profile page](../users-and-access/profile.md). The `make:halogen-page --profile` generator includes it. The component accepts `column_span`, `column_start`, `column_order`, `hidden_on` and visibility conditions, so you can also place it on another schema page for the signed-in user's account.

The **AI access** section lists token names, scopes, resources, creation times, last use and expiry. It also lists connected [OAuth](oauth.md) clients. Without a token store it shows only clients; without either store it is hidden.

**New token** asks for a name, scopes, resources and expiry. **Read** starts selected. Resources default to all, with an option to choose a set. Lifetimes are 7, 30 and 90 days within the panel's maximum; a maximum shorter than a week offers its whole days instead. Every token expires.

The choices come from resources the user may list. A resource the user may create also makes Write, Delete and Actions available. These choices do not replace per-call policy checks. A request containing an unoffered scope, resource or lifetime returns `422`.

Creation requires recent [password confirmation](../users-and-access/password-confirmation.md). After confirmation, the modal resumes and shows the token once, with a copy button and the MCP URL. The response uses `Cache-Control: no-store`; the secret stays out of browser history, storage and logs. Closing the modal discards its displayed copy.

## Send the bearer credential

Send the token in the request's `Authorization` header:

```text
Authorization: Bearer shop_01JF8Z7W2M3K4Q5R6S7T8V9W0X...
```

Its format is `{prefix}{id}{secret}{checksum}`: a ULID, 40 random letters and digits, and an eight-digit hexadecimal CRC32 of the ID and secret. Secret scanners can recognize the prefix and validate the checksum offline. The server parses from the end, so tokens remain valid across prefix changes. Malformed tokens require no database query; valid-shaped tokens load their row and compare the secret's hash in constant time.

Missing, expired and revoked credentials receive `401`, with an authorization challenge instead of a login redirect:

```text
WWW-Authenticate: Bearer resource_metadata="https://shop.example.com/.well-known/oauth-protected-resource/admin/mcp", scope="read"
```

The [MCP resource server](mcp-server.md) checks the origin, bearer credential and panel entry rule. An authenticated request returns `501` from the protected-resource handler.

The shared scope refusal is `403` with `error="insufficient_scope"` and the required scope. To widen a personal token's grant, create another token. An OAuth client obtains wider consent.

## Revoke a token

Choose **Revoke** beside a token to invalidate it; its next call receives `401`. On another user's View page, the user resource's policy must allow both viewing and `revoke_ai_access`:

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

That page offers revocation, without token creation. Token revocation uses `DELETE {panel}/{resource}/{key}/access-tokens/{id}`; client revocation uses `DELETE {panel}/{resource}/{key}/ai-clients/{id}`. The `access-tokens` and `ai-clients` slugs are reserved for a user resource's record pages.

`halogen:prune` deletes tokens expired or revoked more than a day ago. The [security events](../production/security.md) are `AccessTokenCreated`, `AccessTokenRevoked`, `AiClientAuthorized`, `AiClientRevoked`, `AiScopeElevated` and `AiGrantRefused`. Their payloads identify the actor and credential or client, without plaintext tokens or identity assertions.

## Test token authentication

Use `app.halogen().access_token(&user)` to create a test credential and send it to the protected endpoint:

```rust,no_run,test_harness {title="tests/ai_access.rs"}
use app::admin::resources::OrderResource;
use app::models::User;
use halogen::ai::Scope;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn a_token_authenticates_as_its_user(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let token = app.halogen().access_token(&staff)
        .scopes([Scope::Read])
        .only::<OrderResource>()
        .expires_in(30.days())
        .create().await?;
    app.post("/admin/mcp")
        .header("authorization", format!("Bearer {token}"))
        .await
        .assert_status(501);
    Ok(())
}
```

The `501` assertion checks that the request passed authentication. Tool assertions belong in [Test the MCP server, the API and the assistant](../testing/ai-and-api.md).

## See also

- Guide: [Connect AI clients with OAuth](oauth.md)
- Guide: [Serve an MCP server](mcp-server.md)
- Reference: [Profile and account page](../users-and-access/profile.md)
- Testing: [Test the MCP server, the API and the assistant](../testing/ai-and-api.md)
