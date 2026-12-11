---
title: Connect AI clients with OAuth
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

Let team members connect AI clients through browser sign-in and consent, with tokens the client refreshes and the user can revoke.

Before you start: [Serve an MCP server](mcp-server.md). Use personal access tokens for clients that cannot sign in through OAuth.

## Enable the authorization server

Register an OAuth store and call `Mcp::oauth()` on the panel:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen::ai::Mcp;
use halogen_react::React;

use crate::models::{OAuthClient, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .oauth_store::<OAuthClient>()
        .mcp(Mcp::new().oauth())
}
# fn main() {}
```

`laravel halogen:install --ai` generates the store models and migrations. The client model declares `#[halogen::oauth_store(user = User)]`:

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
pub struct OAuthClient {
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

The companion models are `OAuthConsent`, `OAuthAuthorizationCode`, `OAuthToken` and `OAuthIdentity`. The macro's `consents`, `codes`, `tokens` and `identities` arguments select alternative names. Codes and token secrets are stored as SHA-256 hashes.

## Find the endpoints

| Endpoint | Purpose |
|---|---|
| `/.well-known/oauth-authorization-server{panel}` | Authorization-server metadata, RFC 8414 |
| `/.well-known/oauth-protected-resource{panel}/mcp` | Protected-resource metadata, RFC 9728 |
| `{panel}/oauth/authorize` | Sign-in and consent |
| `{panel}/oauth/token` | Code exchange and token refresh |
| `{panel}/oauth/revoke` | Token revocation, RFC 7009 |
| `{panel}/oauth/register` | Dynamic Client Registration, when enabled |

An unauthenticated MCP request receives `401` with a `WWW-Authenticate` challenge pointing to protected-resource metadata. That document identifies the authorization server, whose metadata tells the client where to begin.

## Identify the client

A client can use the HTTPS URL of its Client ID Metadata Document as `client_id`. The server fetches the document for its name, logo and redirect URIs. Fetches reject private, loopback and link-local addresses, follow no redirects, have size and time limits, and cache successful documents.

For clients without a metadata document, enable `Mcp::dynamic_client_registration()`. This exposes the registration endpoint as a fallback. Redirect URIs must match the client's declared values exactly.

## Approve the requested access

The authorization page uses the panel's sign-in layout. It shows the client's name, logo, host, redirect URI and requested scopes. The user can untick scopes, restrict resources and choose **Allow** or **Deny**.

For example, Olivia can grant `read:orders` and `read:products` to Claude. Granting `actions:orders` requires further consent. The server remembers consent per user and client and asks again for scopes outside that grant.

Consent requires a signed-in user and the panel's configured [multi-factor authentication](../users-and-access/mfa.md). The page checks cross-site requests and sends `frame-ancestors 'none'`. Each tool call still checks resource exposure and the user's policies; consent cannot authorize an operation the resource keeps closed.

## Exchange and refresh tokens

The interactive flow uses authorization codes with PKCE `S256`. The server accepts neither implicit nor password grants. It echoes the client's `state` and includes `iss` in authorization responses. Codes expire after five minutes and can be consumed once.

The `resource` parameter names the panel's MCP URL and binds the access token to that audience. The resource server rejects another audience and does not accept session cookies as bearer credentials.

Access tokens are opaque and live one hour. Refresh tokens live 30 days and rotate on use. Reusing a consumed refresh token revokes the client's tokens for that user. The server offers no `offline_access` scope. Token requests are throttled per client and address.

## Revoke a client

Choose **Revoke** in the account page's **AI access** section to revoke a client's grant and tokens. Its next request receives `401`. An admin can revoke another user's clients through that user's View page when its policy permits it, as described in [Give AI clients access](access.md#revoke-a-token).

Authorization, scope elevation and revocation dispatch `AiClientAuthorized`, `AiScopeElevated` and `AiClientRevoked`.

## Make the endpoint reachable

Hosted clients such as Claude and ChatGPT need an internet-reachable HTTPS endpoint matching the metadata's URL. A request with an `Origin` outside the panel's own origin and `Mcp::allowed_origins([..])` receives `403`.

## Troubleshooting

### The client says the server needs no authentication

Check that the client receives the route's `401` and `WWW-Authenticate` header. A proxy that replaces the response or strips that header prevents authorization discovery.

### The consent page says the client is unknown

Check the metadata URL: it must use HTTPS, resolve to a public address, and respond within the fetch limits without redirecting. Enable Dynamic Client Registration for a client without a metadata document.

## See also

- Guide: [Give AI clients access](access.md)
- Guide: [Connect Claude, ChatGPT and VS Code](../../shared/connect-clients.md)
- Guide: [Let your identity provider grant access](enterprise.md)
- Reference: [Security](../concepts/security.md)
