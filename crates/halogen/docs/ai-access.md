# AI access

- [Introduction](#introduction)
- [Scopes and grants](#scopes-and-grants)
- [The access check](#the-access-check)
- [Personal access tokens](#personal-access-tokens)
- [The account page](#the-account-page)
- [Revoking another user's access](#revoking-another-users-access)
- [OAuth and the consent screen](#oauth-and-the-consent-screen)
- [Enterprise-managed authorization](#enterprise-managed-authorization)
- [Security events](#security-events)
- [Pruning](#pruning)
- [Testing](#testing)

## Introduction

An AI client, such as Claude Code, Claude or ChatGPT, works in a panel as one of its users, never as a service account. Every call it makes runs under that user's policies and is recorded as theirs, and the credential it holds carries scopes that narrow what the user may do and never widen it.

A client gets its credential in one of three ways:

- a **personal access token** that the user creates on their profile, for scripts, CI and clients that can't connect with OAuth;
- **OAuth 2.1** as MCP's authorization specification profiles it, where the user allows the client on a consent screen and can revoke it later;
- **enterprise-managed authorization**, where an organization's identity provider decides which AI clients its staff may use, and no consent screen shows.

Each credential carries the same kind of grant, which one function checks on every call.

## Scopes and grants

`halogen::ai::Scope` says what a client may do with a resource's records:

| Scope | On the wire | Lets a client |
|---|---|---|
| `Scope::Read` | `read` | describe a resource, and list, read and search its records |
| `Scope::Write` | `write` | create and update records |
| `Scope::Delete` | `delete` | delete records |
| `Scope::Actions` | `actions` | run the resource's actions |

A scope covers every resource of the panel, or one resource narrowed by its slug, as `read:posts`. There is no wildcard: a grant of everything lists the four scopes.

A `halogen::ai::Grant` is a set of those scopes. `Grant::new([Scope::Read])` reads every resource, and `.only(["posts", "comments"])` narrows each of its scopes to those resources. A token stores its grant as the JSON list of its scopes, and an OAuth access token carries it as its `scope` parameter, the same scopes separated by spaces:

```rust,standalone_crate
# use app::*;
use halogen::ai::{Grant, Scope};

pub fn claude_code() -> Grant {
    // `read:comments read:posts`: Claude Code reads the posts and their comments, and nothing else.
    Grant::new([Scope::Read]).only(["posts", "comments"])
}
# fn main() {}
```

A client asks for the least it needs first. A write that its grant lacks answers `403` with `error="insufficient_scope"` and the one scope it needs, and the client steps up from there, with a new consent or a new token.

## The access check

`halogen::ai::can(&user, &grant, resource, access, operation, record)` is the one check of every AI call. The panel's MCP tools and its assistant call it and nothing else. It allows an operation only where three things agree:

1. the resource's AI access, which keeps a resource closed to AI clients until it opens the operation;
2. the grant, which must cover the operation's scope on the resource's slug;
3. the policy method that the panel calls for the same operation: `view_any` to describe, list and search, `create` to create, and per record `view`, `update` or `delete`. An action's record asks `view`, and the action's own `authorize` runs where the panel runs it.

Its `Decision` says which of them refused: `Closed`, `InsufficientScope` with the scope to step up to, or `Denied` with the policy's answer. Whatever a credential grants, the user's policies cap it.

## Personal access tokens

`laravel halogen:install --ai` writes the tokens' model to `src/models/access_token.rs`, exports it from `crate::models`, and writes the migration of the `halogen_access_tokens` table. The model is marked `#[halogen::access_token(user = User)]`, which implements `halogen::ai::AccessTokenStore` for it with typed queries, each filtered by the user's key, so the `halogen` crate itself needs no database driver. The Forge keeps its staff's tokens in this model:

```rust,standalone_crate
# use app::*;
use halogen::ai::Grant;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

use crate::models::User;

/// A staff member's personal access token, with which an AI client acts as them.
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

The table holds one row for each token:

- a ULID key, which the token's text holds;
- the user's key, of the user model's key type, whose tokens go with the user;
- the name that the user gave it;
- the SHA-256 of its secret, in hex, and never the token itself;
- its grant, as JSON;
- when it expires, when it last authenticated a request, to the minute, when it was revoked, and when it was created.

It is indexed on the hash and on the user and creation time, which the account page lists a user's tokens by. `Panel::access_tokens::<AccessToken>()` keeps the panel's tokens there, and `Panel::mcp(..)` takes the settings of the panel's AI access:

```rust,standalone_crate
# use app::*;
use halogen::Panel;
use halogen::ai::Mcp;
use laravel::time::ToSpan;

use crate::models::{AccessToken, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .access_tokens::<AccessToken>()
        .mcp(
            Mcp::new()
                .token_prefix("forge_")
                .max_token_lifetime(30.days())
                .allowed_origins(["https://claude.ai"]),
        )
}
# fn main() {}
```

- `token_prefix` starts each new token with a prefix of the application's, `halogen_` unless set, so that secret scanners recognize a leaked token by it. A token reads from its end, so tokens made before the prefix changes keep working.
- `max_token_lifetime` caps how long a token lives, 90 days unless set. Every token expires.
- `allowed_origins` lets browsers on those origins reach the panel's MCP server besides the panel's own. A request from any other `Origin` gets a `403`, as MCP's transport requires against DNS rebinding.

A token is one string: the prefix, the row's ID, 40 random letters and digits, and a CRC32 of the ID and those letters in hex, which lets a scanner check a match offline. The client sends it as `Authorization: Bearer ..`. The guard reads the ID from the token's end, loads the row by its key and compares the hash of the random part in constant time, so a malformed token costs no query and a wrong one leaks no timing. An expired or revoked token gets `401` with the `WWW-Authenticate` challenge that names the panel's protected resource metadata, never a redirect to the login page.

The token's plain text exists in one response alone, the one that creates it, which is `Cache-Control: no-store` and never enters a page's props, so the browser's history and its caches never hold it either. Nothing stores or logs it.

## The account page

`halogen::form::AiAccess` places the user's AI access among a page's components. The profile that `laravel make:halogen-page EditProfile --profile` writes includes it, and The Forge's profile places it below the staff member's account and the lines about them:

```rust,standalone_crate
# use app::*;
use halogen::form::{AiAccess, Form, Section, TextInput};
use halogen::{ActionResult, Input};
use serde::{Deserialize, Serialize};

use crate::models::User;
use crate::policies::AdminPolicy;

#[derive(Input, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
}

#[halogen::page(slug = "profile", policy = AdminPolicy::view_panel)]
impl EditProfilePage {
    fn components(form: Form<Profile>) -> Form<Profile> {
        form.components((
            Section::new("Account").schema((TextInput::new(Profile::name).required().max_length(255),)),
            AiAccess::new(),
        ))
    }

    fn mount(user: &User) -> laravel::Result<Profile> {
        Ok(Profile { name: user.name.clone() })
    }

    async fn submit(user: &User, profile: Profile) -> laravel::Result<ActionResult> {
        user.clone().update().name(profile.name).await?;
        Ok(ActionResult::none())
    }
}
# fn main() {}
```

The section lists the user's tokens, each with its scopes, the resources it covers, when it was created, when it was last used and when it expires, and the AI clients connected to them through the panel's OAuth server, each with the host that vouches for it, what it may do and, for a connection that an identity provider granted, that provider. Each has Revoke, which stops it at its next request. A panel that keeps no tokens lists its connected clients alone, and a panel with neither tokens nor an OAuth server sends the section no state, and it shows nothing.

New token opens a modal that asks for:

- a name, such as the client that uses the token;
- its scopes, with Read ticked and the others not. It offers only the scopes that some resource the user reaches allows: Read where the resource's policy lets them list its records, and Write, Delete and Actions where it also lets them create one, so a user who only reads, such as The Forge's board members, is offered Read alone;
- its resources: all of them, or a chosen set of those the user can list;
- its lifetime: 7, 30 or 90 days, each within the panel's `max_token_lifetime`.

The server checks the same offer, so a request that asks for a scope, a resource or a lifetime the modal didn't offer, as a forged one does, gets a `422`. Creating a token asks for a recent confirmation, as an action that [requires one](actions.md) does: a user who hasn't confirmed it's them within the panel's `password_confirmation` timeout goes to the confirm page, which returns them to the page with New token open again. The modal then shows the token once, with a copy button, beside the panel's MCP URL, `{panel}/mcp`.

`AiAccess` takes the placement modifiers of a form's other content, `column_span`, `column_start`, `column_order`, `hidden_on` and the conditions, and lives on any schema page of the user's own.

## Revoking another user's access

An admin sees and revokes another user's tokens and connected clients from that user's View page, on the resource whose model is the panel's user. The resource's policy decides who may, with an optional method, `revoke_ai_access`, which takes the user and the record and returns `bool` or `Access`, sync or async. Without it nobody may. The Forge's admins clear a contributor's forgotten token from his Staff page:

```rust,standalone_crate
# use app::*;
use laravel::auth::Access;

use crate::models::User;

pub struct StaffPolicy;

impl StaffPolicy {
    /// Sees and revokes a colleague's AI access. Staff manage their own on their profile.
    pub fn revoke_ai_access(user: &User, member: &User) -> Access {
        if user.id == member.id {
            Access::deny("Manage your own on your profile.")
        } else if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only admins revoke a colleague's AI access.")
        }
    }
}
# fn main() {}
```

The View page shows the section without New token, and each Revoke goes to `DELETE {panel}/{resource}/{key}/access-tokens/{id}` for a token or `DELETE {panel}/{resource}/{key}/ai-clients/{id}` for a client, which checks the record's View page's policy, then `revoke_ai_access`, and revokes it on the admin's behalf. A record page of the resource can't take `access-tokens` or `ai-clients` as its slug.

## OAuth and the consent screen

MCP hosts such as Claude and ChatGPT connect through OAuth, with consent and revocation per client. `Mcp::oauth()` turns on the panel's authorization server, which follows OAuth 2.1 and MCP's authorization specification:

- the authorization code grant with PKCE (`S256`) alone, without the implicit or password grants;
- clients register by their Client ID Metadata Document, an HTTPS `client_id` whose metadata the server fetches through a client that refuses private, loopback and link-local addresses and follows no redirect, within size and time limits and through the cache; Dynamic Client Registration (RFC 7591) only where the application turns it on;
- RFC 8414 metadata at `/.well-known/oauth-authorization-server{panel}`, the RFC 8707 `resource` parameter bound to each token's audience, and the RFC 9207 `iss` parameter on every authorization response;
- endpoints under the panel: `{panel}/oauth/authorize`, `{panel}/oauth/token`, `{panel}/oauth/revoke` and, with registration on, `{panel}/oauth/register`;
- short-lived opaque access tokens, stored as hashes as personal access tokens are, rotating refresh tokens, exact `redirect_uri` matching and a single-use `state`.

The panel's MCP server, at `{panel}/mcp`, serves its protected resource metadata (RFC 9728) at `/.well-known/oauth-protected-resource{panel}/mcp`, and accepts an OAuth token only when its audience is that URL, so a token issued for another resource, or the panel's session cookie, is refused.

The consent screen is the panel's own page, in its auth layout, behind its login and second factor, protected against CSRF and never framed. It names the client, its logo and host, the redirect URI and each scope it asks for, and the user can untick scopes and narrow the resources before Allow or Deny. A consent is remembered per user and client, so a client asks again only for a scope it didn't have, and the account page lists the client with Revoke, which revokes its tokens.

## Enterprise-managed authorization

An organization that runs a panel for its staff can manage AI clients in its identity provider, as it manages access to its other business applications, rather than have each employee consent per server. The panel implements MCP's Enterprise-Managed Authorization extension (`io.modelcontextprotocol/enterprise-managed-authorization`), a profile of the IETF's Identity Assertion JWT Authorization Grant: the user signs in to the MCP client through the organization's identity provider, the client exchanges that sign-in at the provider for an identity assertion (an ID-JAG), which the provider issues only if its policy lets that user use that client with this server, and the client presents it at the panel's token endpoint with `grant_type=urn:ietf:params:oauth:grant-type:jwt-bearer`. No browser reaches the consent screen: the provider's policy is the grant.

The deploy trusts one identity provider, from the `halogen.mcp.enterprise` config section:

| Variable | Holds |
|---|---|
| `HALOGEN_MCP_IDP_ISSUER` | The provider's issuer. Without it the grant is off, and an assertion is refused. |
| `HALOGEN_MCP_IDP_JWKS_URI` | Where its signing keys are published. |
| `HALOGEN_MCP_IDP_ALGORITHMS` | The signing algorithms it may use, never `none`. |
| `HALOGEN_MCP_IDP_TENANT` | The `tenant` claim of a multi-tenant issuer. |

With the grant on, the server's metadata lists `urn:ietf:params:oauth:grant-type:jwt-bearer` in `grant_types_supported` and `urn:ietf:params:oauth:grant-profile:id-jag` in `authorization_grant_profiles_supported`; with it off, neither.

The token endpoint issues nothing, and answers `invalid_grant`, unless the assertion's `typ` is `oauth-id-jag+jwt`, its signature verifies against the provider's keys with one of the allowed algorithms, its `iss` is the trusted issuer, its `aud` is the panel's authorization server, its `client_id` is the client that authenticated, it hasn't expired, its `jti` hasn't been used, and its `resource`, when present, is the panel's MCP URL. The issuer and the subject link to an existing user, and the first time, the `email` claim to a user whose email is verified; a subject that matches no user is refused and never created, and the panel's access rule runs as it does at login. The assertion's `scope` reads as the panel's scopes, and the user's policies cap it. The access token is short-lived and bound to the panel's MCP URL, with no refresh token: the client asks the provider for a new assertion. A client known by its metadata document may come to the token endpoint first, without a consent screen, and the endpoint reads its document. The account page lists the connection among the user's connected clients, marked with the provider, and its Revoke revokes the client's tokens; whether the provider issues another assertion is its policy.

## Security events

Each change of a user's AI access dispatches a [security event](security.md) that the panel logs and that the application's listeners hear:

| Event | When |
|---|---|
| `AccessTokenCreated` | A user created a personal access token, with its name, grant and expiry, never its plain text. |
| `AccessTokenRevoked` | A user revoked their token, or an admin another user's, with both of them. |
| `AiClientAuthorized` | A user allowed an AI client, or an identity provider granted it, which it names. |
| `AiClientRevoked` | A user, or an admin, revoked a client's access. |
| `AiScopeElevated` | A user granted a client scopes it didn't have, as a step-up asks. |
| `AiGrantRefused` | The authorization server refused an identity provider's assertion, with the reason, never the assertion. |

## Pruning

`halogen:prune` deletes the tokens that expired or were revoked more than a day ago, with the rest of the panel's stale records. Schedule it as the [deployment guide](deployment.md) shows.

## Testing

`app.halogen().access_token(&user)` creates a user's token for a test, as New token would, without its confirmation, and returns its plain text for the `Authorization` header of the test's requests. It reads every resource for the panel's longest lifetime unless `scopes`, `only::<R>()` and `expires_in` say otherwise. `ai_access()` on a page that `assert_halogen()` read returns the `AiAccessState` that the profile or a user's View page shows, and `assert_security_event` checks the events above:

```rust,no_run,test_harness
use app::admin::profile::ProfilePage;
use app::admin::resources::PostResource;
use app::models::{Publication, User};
use halogen::ai::Scope;
use halogen::events::AccessTokenCreated;
use halogen::testing::assert_security_event;
use halogen::testing::prelude::*;
use laravel::event;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::json;

#[laravel::test]
async fn an_editor_keeps_a_read_token_for_the_posts(app: Application) -> laravel::Result<()> {
    let forge = Publication::factory().create().await?;
    let editor = User::factory().editor().has(User::publications, &forge).create().await?;
    let events = event::fake();

    let token = app
        .halogen()
        .tenant(&forge)
        .access_token(&editor)
        .name("Claude Code")
        .scopes([Scope::Read])
        .only::<PostResource>()
        .expires_in(30.days())
        .create()
        .await?;
    assert!(token.starts_with("halogen_"));
    assert_security_event::<AccessTokenCreated>(&events, |event| event.actor == json!(editor.id));

    let access = app
        .halogen()
        .tenant(&forge)
        .page::<ProfilePage>()
        .acting_as(&editor)
        .with_multi_factor_challenge_passed(&editor)
        .await
        .assert_halogen()
        .ai_access()
        .expect("the profile shows the editor's AI access");
    assert_eq!(access.tokens[0].name, "Claude Code");
    assert_eq!(access.tokens[0].grant.scopes, ["read"]);
    Ok(())
}
```
