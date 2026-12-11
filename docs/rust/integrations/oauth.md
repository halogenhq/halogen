---
title: Connect clients with OAuth
description: Connect AI clients through the panel’s OAuth server with PKCE, scoped consent, rotating refresh tokens and revocation.
type: how-to
related:
  - integrations/access
  - shared/connect-clients
  - integrations/enterprise
  - concepts/security
prerequisites:
  - integrations
---

Let staff connect a client through browser sign-in and scoped consent. Configure the [MCP server](mcp-server.md) and generated AI storage before enabling OAuth.

## Enable the authorization server

Register the client store and enable OAuth on MCP:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen::ai::Mcp;
use halogen_react::React;

use crate::models::{OauthClient, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .oauth_store::<OauthClient>()
        .mcp(Mcp::new().oauth())
}
# fn main() {}
```

`laravel halogen:install --ai` supplies five models and their migrations. The client model implements the store:

```rust,standalone_crate {title="src/models/oauth_client.rs"}
# use app::*;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

use crate::models::User;

/// An AI client that staff connect to the shop's MCP server, such as Claude, known by its metadata document or
/// registered, which holds the store of the panel's OAuth server.
#[model(table = "halogen_oauth_clients")]
#[halogen::oauth_store(user = User)]
pub struct OauthClient {
    pub id: Ulid,
    pub client_id: String,
    pub name: String,
    pub client_uri: Option<String>,
    pub logo_uri: Option<String>,
    pub redirect_uris: Json<Vec<String>>,
    pub is_registered: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
# fn main() {}
```

Rust names these types `OauthClient`, `OauthConsent`, `OauthAuthorizationCode`, `OauthToken` and `OauthIdentity`. `#[halogen::oauth_store]` uses the four companion models from `crate::models`; its `consents`, `codes`, `tokens` and `identities` arguments can override their names. Codes and token secrets are hashed in storage.

## Find the endpoints

| Route | Purpose |
|---|---|
| `/.well-known/oauth-authorization-server{panel}` | Authorization-server metadata |
| `/.well-known/oauth-protected-resource{panel}/mcp` | MCP resource metadata |
| `{panel}/oauth/authorize` | Sign-in and consent |
| `{panel}/oauth/token` | Code exchange and refresh |
| `{panel}/oauth/revoke` | Revocation |
| `{panel}/oauth/register` | Optional dynamic client registration |

An unauthenticated MCP challenge points to resource metadata, which identifies the authorization server. [Connect clients](../../shared/connect-clients.md) describes the client-side discovery and setup.

## Identify the client

Clients can identify themselves by an HTTPS Client ID Metadata Document. Fetching it rejects private addresses, redirects and responses beyond its size and time limits. The declared redirect URI must match exactly.

`Mcp::dynamic_client_registration` enables registration for clients without metadata documents. Keep it disabled unless needed. `allowed_origins` explicitly permits browser origins beyond the panel's own; others receive `403`.

## Approve the requested access

Consent shows the client identity, destination and requested scopes. Users can narrow the grant to scopes and resources before choosing **Allow** or **Deny**. Existing consent covers its accepted scopes; elevation requires consent again.

The user must pass panel admission and configured multi-factor authentication. Neither consent nor a credential can widen the user's policies. The consent response disallows framing and protects cross-site submissions.

## Exchange and refresh tokens

Authorization codes require PKCE `S256`, expire after five minutes and work once. Implicit and password grants are refused. Responses echo `state` and include the issuer.

The `resource` parameter binds the opaque access token to the panel's MCP audience. Access tokens last one hour. Refresh tokens last 30 days and rotate; reuse revokes the user's tokens for that client. There is no `offline_access` scope.

## Revoke a client

**AI access** lists connections on the account page. Revocation removes consent and tokens; the next request receives `401`. An authorized admin can revoke through the member's resource page. Security events identify authorization, elevation and revocation without storing token plaintext in their payloads.

## Make the endpoint reachable

Hosted clients need a public HTTPS endpoint matching discovery metadata. Preserve `WWW-Authenticate` through proxies. If discovery cannot identify the client, inspect its metadata response and redirect URI rather than weakening token validation.

## See also

- How-to: [Give clients scoped access](access.md)
- How-to: [Let an identity provider grant access](enterprise.md)
- Explanation: [Security boundaries](../concepts/security.md)
- Testing: [Test MCP](../testing/mcp.md)
