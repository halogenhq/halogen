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

Team members connect an AI client by signing in through the browser and approving what it may do. The client receives tokens that it refreshes on its own, and the user can revoke them at any time.

Before you start: [Serve an MCP server](mcp-server.md). A client that can't sign in through OAuth uses a personal access token instead.

## Enable the authorization server

Register the OAuth store on the panel and turn OAuth on for its MCP server with `Mcp::oauth()`:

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

`laravel halogen:install --ai` writes the store's five models and their migrations. The client model carries `#[halogen::oauth_store(user = User)]`, which makes it the store:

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

The store finds its four companion models in `crate::models` by name: `OauthConsent`, `OauthAuthorizationCode`, `OauthToken` and `OauthIdentity`. The macro's `consents`, `codes`, `tokens` and `identities` arguments name other models in their place. The tables are `halogen_oauth_clients`, `halogen_oauth_consents`, `halogen_oauth_authorization_codes`, `halogen_oauth_tokens` and `halogen_oauth_identities`. Codes and token secrets are stored as SHA-256 hashes, never in plain text.

## Find the endpoints

| Endpoint | Purpose |
|---|---|
| `/.well-known/oauth-authorization-server{panel}` | Authorization-server metadata, RFC 8414 |
| `/.well-known/oauth-protected-resource{panel}/mcp` | Protected-resource metadata, RFC 9728 |
| `{panel}/oauth/authorize` | Sign-in and consent |
| `{panel}/oauth/token` | Code exchange and token refresh |
| `{panel}/oauth/revoke` | Token revocation, RFC 7009 |
| `{panel}/oauth/register` | Dynamic Client Registration, when the panel turns it on |

An MCP request without a credential receives `401` with a `WWW-Authenticate` challenge that points to the protected-resource metadata. That document names the authorization server, whose own metadata tells the client where to begin.

## Identify the client

A client can use the HTTPS URL of its Client ID Metadata Document as its `client_id`. The server fetches the document for the client's name, logo and redirect URIs. The fetch refuses private, loopback and link-local addresses, follows no redirect, and stops at its size and time limits. A document that loads is cached.

A client without a metadata document registers itself when the panel calls `Mcp::dynamic_client_registration()`, which opens the registration endpoint. Either way, a redirect URI must match one the client declared, character for character.

## Approve the requested access

The consent page uses the panel's sign-in layout. It shows the client's name, logo and host, the redirect URI and the scopes it asks for. The user can untick scopes, narrow them to some resources, and choose **Allow** or **Deny**.

For example, Olivia grants Claude `read:orders` and `read:products`. When Claude later asks for `actions:orders`, the page asks her again. The server remembers each user's consent per client and asks only for scopes outside what that user granted.

Consent needs a signed-in user who has passed the panel's [multi-factor authentication](../users-and-access/mfa.md). The page refuses cross-site requests and sends `frame-ancestors 'none'`. Every tool call still checks what the resource exposes and what the user's policies allow, so consent never opens an operation that the resource keeps closed.

## Exchange and refresh tokens

The interactive flow uses authorization codes with PKCE `S256`. The server accepts neither the implicit nor the password grant. It echoes the client's `state` and adds `iss` to each authorization response. A code expires after five minutes and works once.

The `resource` parameter names the panel's MCP URL and binds the access token to that audience. The resource server refuses a token issued for another audience, and it never takes a session cookie as a bearer credential.

Access tokens are opaque and live one hour. Refresh tokens live 30 days and rotate on each use. A refresh token used a second time revokes every token of that client for that user. The server offers no `offline_access` scope. Token requests are throttled per client and per address.

## Revoke a client

**Revoke** in the **AI access** section of the account page removes a client's grant and its tokens, and the client's next request receives `401`. An admin revokes another user's clients from that user's View page when the policy allows it, as [Give AI clients access](access.md#revoke-a-token) shows.

Authorizing a client, widening its scopes and revoking it dispatch `AiClientAuthorized`, `AiScopeElevated` and `AiClientRevoked`.

## Make the endpoint reachable

Hosted clients such as Claude and ChatGPT reach the panel from the internet, so the MCP endpoint needs a public HTTPS URL that matches the one in the metadata. A request whose `Origin` is neither the panel's own origin nor one of `Mcp::allowed_origins([..])` receives `403`.

## Troubleshooting

### The client says the server needs no authentication

Check that the client receives the route's `401` with its `WWW-Authenticate` header. A proxy that replaces that response or strips the header hides the authorization server from the client.

### The consent page says the client is unknown

Check the client's metadata URL: it uses HTTPS, resolves to a public address and answers within the fetch's limits without a redirect. For a client without a metadata document, turn on Dynamic Client Registration.

## See also

- Guide: [Give AI clients access](access.md)
- Guide: [Connect Claude, ChatGPT and VS Code](../../shared/connect-clients.md)
- Guide: [Let your identity provider grant access](enterprise.md)
- Reference: [Security](../concepts/security.md)
