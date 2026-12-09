---
title: Connect AI clients with OAuth
description: Run the panel's OAuth 2.1 authorization server so AI clients connect with the user's consent, PKCE and scopes they can narrow and revoke.
type: how-to
related:
  - ai-and-apis/access
  - ai-and-apis/connect-clients
  - ai-and-apis/enterprise
  - production/security
prerequisites:
  - ai-and-apis
---

Let an admin connect Claude or ChatGPT to the shop by signing in and approving what it may do, with no token to copy, and revoke it later from her account page.

Before you start: [Serve an MCP server](mcp-server.md). OAuth signs clients in to it; [personal access tokens](access.md) serve the clients that can't use OAuth.

## Turn the authorization server on

`Mcp::oauth()` turns on the panel's OAuth 2.1 authorization server, profiled as MCP's authorization specification requires:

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

`laravel halogen:install --ai` writes the model of its store, marked `#[halogen::oauth_store(user = User)]`, and the migrations of its clients, consents, authorization codes, tokens and identity links. Each secret is stored as a SHA-256 hash.

The store uses `OAuthClient`, `OAuthConsent`, `OAuthAuthorizationCode`, `OAuthToken` and `OAuthIdentity` by default. The `consents`, `codes`, `tokens` and `identities` macro arguments name alternatives. The client model holds the store declaration:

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

## Know the endpoints

| Endpoint | Does |
|---|---|
| `/.well-known/oauth-authorization-server{panel}` | The server's metadata (RFC 8414) |
| `/.well-known/oauth-protected-resource{panel}/mcp` | The MCP server's metadata (RFC 9728), naming this authorization server |
| `{panel}/oauth/authorize` | The consent screen |
| `{panel}/oauth/token` | Issues and refreshes tokens |
| `{panel}/oauth/revoke` | Revokes a token (RFC 7009) |
| `{panel}/oauth/register` | Dynamic Client Registration, only when you turn it on |

A client that calls the MCP server without a token gets `401` with a `WWW-Authenticate` challenge naming the resource's metadata. It reads the metadata, finds this server, and starts the flow. A client with a metadata document identifies itself by that document's URL.

## Know the flow

The server follows OAuth 2.1 with MCP's profile:

- **Authorization code with PKCE only**, with the `S256` method. No implicit or password grant.
- **Clients identify by URL.** A client's `client_id` is an HTTPS URL of its Client ID Metadata Document, which the server fetches to learn its name, logo and redirect URIs. The fetch refuses private, loopback and link-local addresses, follows no redirect, caps the size and the time, and caches the document. Dynamic Client Registration (RFC 7591) is a fallback you turn on for clients that need it.
- **Tokens for this server alone.** The `resource` parameter (RFC 8707) is required and becomes the token's audience: the panel's MCP URL. The MCP server refuses a token issued for anything else, and the panel's session cookie.
- **The issuer on every response.** Each authorization response carries `iss` (RFC 9207), so a client can't be sent another server's code.
- **Opaque access tokens that live one hour**, stored as hashes, so a revocation holds on the next call, with rotating refresh tokens that live 30 days. Authorization codes live five minutes. Redirect URIs match exactly, `state` is single-use, and `offline_access` isn't offered.

The token endpoint is throttled per client and per address.

## Ask for consent

`{panel}/oauth/authorize` is a page of the panel, in its sign-in layout. It names the client, its logo and its host from the metadata document, the redirect URI, and each scope requested. The user can untick scopes and narrow the resources before **Allow** or **Deny**:

1. Olivia connects Claude to the shop and grants **Read** on Orders and Products.
2. The remembered grant covers `read:orders` and `read:products`.
3. To grant order actions too, Olivia approves `actions:orders` in a later consent.

Consent narrows the resource's exposure. It can't enable a write or action that the resource's AI access doesn't expose.

The page requires a signed-in user and, in a panel with [multi-factor authentication](../users-and-access/mfa.md), their second factor. It is protected against cross-site requests and can't be framed (`frame-ancestors 'none'`). A consent is remembered per user and client, so a client asks again only for a scope it doesn't hold yet.

## Revoke a client

The account page's **AI access** section lists each connected client with its scopes and **Revoke**, which revokes its tokens: the client's next call gets `401`. An admin revokes another user's clients from that user's View page, as for [tokens](access.md#revoke-a-token).

Authorizing a client, widening its scopes and revoking it are the security events `AiClientAuthorized`, `AiScopeElevated` and `AiClientRevoked`.

## Expose the panel

A hosted client such as Claude or ChatGPT connects from its own servers, so the panel must be reachable from the internet over HTTPS at the URL in its metadata. A request whose `Origin` header names a site other than the panel's own, or one of `Mcp::allowed_origins([..])`, gets `403`, as MCP's transport requires against DNS rebinding.

## Troubleshooting

### The client says the server needs no authentication

The client didn't receive the `401` challenge. A proxy that answers unauthenticated requests itself, or strips `WWW-Authenticate`, hides it; let the MCP route's responses through unchanged.

### The consent page says the client is unknown

The server couldn't fetch the client's metadata document: its URL isn't HTTPS, resolves to a private address, redirects, or is too large or too slow. Clients that don't publish one need Dynamic Client Registration turned on.

## See also

- Guide: [Give AI clients access](access.md)
- Guide: [Connect Claude, ChatGPT and VS Code](connect-clients.md)
- Guide: [Let your identity provider grant access](enterprise.md)
- Reference: [Security](../production/security.md)
