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

Let staff connect a client to the [MCP server](mcp-server.md) by signing in and choosing what it may do. The panel issues credentials for that server and keeps consent on the user's account.

## Enable the authorization server

Run `laravel halogen:install --ai` and apply the migrations. Register `OauthClient` with `Panel::oauth_store` and enable `Mcp::oauth` in the panel builder.

::include[../../../rust/examples/shop/src/docs/integrations/oauth.rs#integrations/oauth/1]{meta='title="src/admin/mod.rs"'}

The generated `OauthClient` stores the client ID, name, optional links, redirect URIs and registration state. `#[halogen::oauth_store(user = User)]` connects it to the panel's user model.

::include[../../../rust/examples/shop/src/models/oauth_client.rs#integrations/oauth/2]{meta='title="src/models/oauth_client.rs"'}

The macro looks in `crate::models` for `OauthConsent`, `OauthAuthorizationCode`, `OauthToken` and `OauthIdentity`. Override their names with `consents`, `codes`, `tokens` and `identities`. The store keeps hashes of codes and token secrets.

## Find the endpoints

Start with the resource metadata URL in the MCP server's authentication challenge. The metadata identifies the authorization server. For Shop, substitute `/admin` for `{panel}`.

| Route | Purpose |
|---|---|
| `/.well-known/oauth-authorization-server{panel}` | Authorization-server metadata |
| `/.well-known/oauth-protected-resource{panel}/mcp` | MCP resource metadata |
| `{panel}/oauth/authorize` | Sign-in and consent |
| `{panel}/oauth/token` | Code exchange and refresh |
| `{panel}/oauth/revoke` | Revocation |
| `{panel}/oauth/register` | Optional dynamic client registration |

See [Connect clients](../../shared/connect-clients.md) for discovery and client configuration.

## Identify the client

A client can supply an HTTPS Client ID Metadata Document. Halogen rejects private addresses, redirects and responses beyond the fetch limits. The redirect URI must match the declared value exactly.

For clients without a metadata document, opt into `Mcp::dynamic_client_registration`. Registration is off by default. Use `Mcp::allowed_origins` for browser origins beyond the panel's origin. An unlisted foreign origin gets 403.

## Approve the requested access

The user must pass panel admission and any required second factor. The consent screen identifies the client, destination and requested scopes. The user can narrow the scopes and resources before choosing **Allow** or **Deny**.

Existing consent covers the accepted grant. Additional access requires consent again. User policies still apply on every call. The consent response blocks framing and protects against cross-site submissions.

## Exchange and refresh tokens

Use the authorization code flow with PKCE `S256`. Codes last five minutes and work once. The authorization response includes the issuer and echoes `state`. The server rejects implicit and password grants.

The `resource` parameter binds the opaque access token to the MCP server. Access tokens last one hour. Refresh tokens last 30 days and rotate on use. Reuse revokes that user's tokens for the client. The panel has no `offline_access` scope.

## Revoke a client

Open **AI access** on the account page and revoke the connection. This removes consent and tokens. The next request gets 401. An authorized admin can do the same on the member's record page. [Client events](access.md#follow-token-and-client-events) record grants, scope increases and revocations without token secrets.

## Make the endpoint reachable

For hosted clients, publish the HTTPS endpoint named in discovery metadata. Preserve `WWW-Authenticate` through the proxy. If client identification fails, check the metadata response and compare the redirect URI exactly.

## See also

- How-to: [Give clients scoped access](access.md)
- How-to: [Let an identity provider grant access](enterprise.md)
- Explanation: [Security boundaries](../concepts/security.md)
- Testing: [Test MCP](../testing/mcp.md)
