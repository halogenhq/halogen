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

Let staff connect a client to the [MCP server](mcp-server.md) by signing in and choosing what it may do. The panel issues credentials for that server and keeps the consent on the user's account.

## Enable the authorization server

Run `laravel halogen:install --ai` and apply the migrations. Name the server's tables with `Panel::oauth::<OauthClient>()` and turn on `Mcp::oauth` in the panel's builder.

::include[../../../rust/examples/shop/docs/integrations/src/oauth.rs#integrations/oauth/1]{meta='title="src/admin/mod.rs"'}

The generated `OauthClient` stores the client's ID, its name, optional links, its redirect URIs and its registration's state. `#[halogen::oauth_store(user = User)]` ties it to the panel's user model.

::include[../../../rust/examples/shop/src/models/oauth_client.rs#integrations/oauth/2]{meta='title="src/models/oauth_client.rs"'}

The macro looks in `crate::models` for `OauthConsent`, `OauthAuthorizationCode`, `OauthToken` and `OauthIdentity`, whose names `consents`, `codes`, `tokens` and `identities` override. The store keeps hashes of the codes and the tokens' secrets.

## Find the endpoints

Start from the resource metadata's URL in the MCP server's authentication challenge, whose metadata names the authorization server. For Shop, `{panel}` is `/admin`.

| Route | Purpose |
|---|---|
| `/.well-known/oauth-authorization-server{panel}` | The authorization server's metadata |
| `/.well-known/oauth-protected-resource{panel}/mcp` | The MCP resource's metadata |
| `{panel}/oauth/authorize` | Sign-in and consent |
| `{panel}/oauth/token` | Code exchange and refresh |
| `{panel}/oauth/revoke` | Revocation |
| `{panel}/oauth/register` | Optional dynamic client registration |

[Connect clients](../../shared/connect-clients.md) covers discovery and the clients' configuration.

## Identify the client

A client can supply an HTTPS Client ID Metadata Document. Halogen refuses private addresses, redirects and responses past the fetch's limits, and the redirect URI must match the declared one exactly.

A client without a metadata document needs `Mcp::dynamic_client_registration`, which is off by default. `Mcp::allowed_origins` admits browser origins beyond the panel's own, and any other origin gets a `403`.

## Approve the requested access

The user passes the panel's admission and any second factor it asks for. The consent screen names the client, the destination and the requested scopes, and the user narrows the scopes and resources before choosing **Allow** or **Deny**.

A consent covers the grant it accepted, and more access asks again. The user's policies apply on every call. The consent's response refuses framing and cross-site submissions.

## Exchange and refresh tokens

Take the authorization code flow with PKCE `S256`. A code lasts five minutes and works once. The authorization's response holds the issuer and echoes `state`. The server refuses the implicit and password grants.

The `resource` parameter binds the opaque access token to the MCP server. Access tokens last an hour. Refresh tokens last 30 days and rotate on use, and a reuse revokes that user's tokens of the client. The panel has no `offline_access` scope.

The MCP server's [rate limits](mcp-server.md) count a client's calls by the client, so a refresh starts no budget of its own.

## Revoke a client

Open **AI access** on the account page and revoke the connection, which removes the consent and the tokens. The next request gets a `401`. An admin whom the policy allows does the same on the member's record page. [Client events](access.md#follow-token-and-client-events) record grants, wider scopes and revocations, without the tokens' secrets.

## Make the endpoint reachable

For hosted clients, publish the HTTPS endpoint that the discovery metadata names, and keep `WWW-Authenticate` through the proxy. When a client fails to identify itself, check the metadata's response and compare the redirect URI exactly.

## See also

- How-to: [Give clients scoped access](access.md)
- How-to: [Let an identity provider grant access](enterprise.md)
- Explanation: [Security boundaries](../concepts/security.md)
- Testing: [Test MCP](../testing/mcp.md)
