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
---

Let a member of the team give Claude Code, a CI job or a script a token that reads the orders as them, for 30 days, and nothing more.

Before you start: read [AI and APIs](index.md) for the access check every call runs. A token authenticates calls to the panel's [MCP resource server](mcp-server.md).

## Know the scopes

A credential carries scopes, which narrow what its user may do and never widen it:

| Scope | Allows | On the wire |
|---|---|---|
| `Scope::Read` | Describe, list, read and search | `read` |
| `Scope::Write` | Create and update | `write` |
| `Scope::Delete` | Delete | `delete` |
| `Scope::Actions` | Run actions | `actions` |

`halogen::ai::Scope` holds them. Narrowed to one resource, a scope is written with the resource's slug, as `read:orders`. There's no wildcard: a grant of every resource lists the four scopes alone.

A `Grant` groups scopes. `only` narrows every scope to the named resource slugs:

```rust,standalone_crate {title="src/admin/ai_access.rs"}
use halogen::ai::{Grant, Scope};

pub fn read_orders() -> Grant {
    Grant::new([Scope::Read]).only(["orders", "products"])
}
# fn main() {}
```

`halogen::ai::can(&user, &grant, resource, access, operation, record)` checks resource access first, then the grant, then the policy. Its `Decision` is `Allowed`, `Closed`, `InsufficientScope` with the needed scope, or `Denied` with the policy's answer. Describe, list and search ask `view_any`; create asks `create`; read, update and delete ask the corresponding record ability. Actions ask `view` for the record, then run their own authorization in the action path.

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

The table is indexed on `token_hash` and on `user_id` with `created_at`. The macro implements `halogen::ai::AccessTokenStore` with user-scoped queries for the model, so the `halogen` crate needs no database driver.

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

## Let users create tokens

The account page's **AI access** section is a built-in component, `AiAccess::new()`, from `halogen::form`, which `make:halogen-page --profile` places in the [profile page](../users-and-access/profile.md) it writes. It lists the user's tokens, with their name, scopes, resources, creation, last use and expiry, and the clients they connected through [OAuth](oauth.md), each with **Revoke**.

`AiAccess` takes the form content placement modifiers `column_span`, `column_start`, `column_order`, `hidden_on` and visibility conditions. It can sit on any schema page that manages the signed-in user's account.

**New token** opens a modal:

- a name;
- the scopes as checkboxes, **Read** ticked and the others not, offering only the scopes that some resource the user reaches allows, so a user who may only read sees **Read** alone;
- the resources, all of them by default, or a chosen set of those the user reaches;
- an expiry of 7, 30 or 90 days. Every token expires.

Creating a token asks the user to [confirm their password](../users-and-access/password-confirmation.md) if they haven't recently, then resumes. The modal shows the token once, with a copy button and the panel's MCP URL. The response is `Cache-Control: no-store` and kept out of the browser's history, and the panel never stores or logs the token's text: closing the modal is the last time anyone sees it.

A request for a scope, resource or lifetime the modal didn't offer answers `422`. Read is offered for resources the user may list; Write, Delete and Actions also require a resource they may create. Per-call policy checks still cap every scope. The section shows only connected clients without a token store, and hides when neither store is registered.

## Set the token's prefix and lifetime

A token reads `{prefix}{id}{secret}{checksum}`: the prefix, the row's ID, 40 random characters, and a CRC32 of both. A secret scanner can match the prefix and check the checksum offline, without calling the panel, so a token pasted into a commit can be caught. The panel reads the ID from the end, loads the row, and compares the hash of the secret in constant time. Malformed tokens cost no query, and changing the prefix leaves existing tokens valid.

`Mcp::token_prefix` sets the prefix, `halogen_` unless set, and `Mcp::max_token_lifetime` caps the expiry the modal offers, 90 days unless set:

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

## Use a token

A client sends the token as a bearer credential:

```text
Authorization: Bearer shop_01JF8Z7W2M3K4Q5R6S7T8V9W0X...
```

A request with no credential, or with an expired or revoked token, gets `401` with a challenge that names where the panel describes its authorization, never a redirect to the login page:

```text
WWW-Authenticate: Bearer resource_metadata="https://shop.example.com/.well-known/oauth-protected-resource/admin/mcp", scope="read"
```

The MCP resource server authenticates the credential and checks the origin and panel entry rule. An authenticated call answers `501`.

The shared scope check returns `403` with `error="insufficient_scope"` and the scope it needs. A client starts with `read`, and a write it then attempts names `write`: the user creates a new token with it, or consents to the wider scope through OAuth.

## Revoke a token

**Revoke** on the account page ends a token at once: its next call gets `401`. An admin sees and revokes another user's tokens and connected clients from that user's View page, when the user resource's policy allows `revoke_ai_access`:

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

The View page offers revocation alone. Token revocation uses `DELETE {panel}/{resource}/{key}/access-tokens/{id}`; client revocation uses `DELETE {panel}/{resource}/{key}/ai-clients/{id}`. Each checks the View policy and `revoke_ai_access`. These two slugs are reserved for a user resource's record pages.

`halogen:prune` deletes the tokens that expired or were revoked more than a day ago.

## Know what's logged

Each of these is a [security event](../production/security.md), with the actor and the token or client: `AccessTokenCreated`, `AccessTokenRevoked`, `AiClientAuthorized`, `AiClientRevoked`, `AiScopeElevated` and `AiGrantRefused`. Events carry the actor and the token or client identifier, never a token's plain text or an identity assertion.

## Test with a token

`app.halogen().access_token(&user)` creates a token for a test and returns its text for the `Authorization` header:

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

[Test the MCP server, the API and the assistant](../testing/ai-and-api.md) covers the assertions.

## See also

- Guide: [Connect AI clients with OAuth](oauth.md)
- Guide: [Serve an MCP server](mcp-server.md)
- Reference: [Profile and account page](../users-and-access/profile.md)
- Testing: [Test the MCP server, the API and the assistant](../testing/ai-and-api.md)
