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

Staff connect a client to the [MCP server](mcp-server.md) by signing in and choosing what it may do. The panel issues the client's credentials for that server and keeps the consent on the user's account.

## Enable the authorization server

Run `laravel halogen:install --ai` and apply the migrations. `Panel::oauth::<OauthClient>()` names the store of the server's tables, and `Mcp::oauth` turns the server on beside the MCP server that its tokens reach:

::include[../../../rust/examples/shop/docs/integrations/src/oauth.rs#integrations/oauth/1]{meta='title="src/admin/mod.rs"'}

The generated `OauthClient` keeps the client's ID, its name, its optional links, its redirect URIs and whether it registered itself. It derives `halogen::OauthStore` after its `#[model(..)]`:

::include[../../../rust/examples/shop/src/models/oauth_client.rs#integrations/oauth/2]{meta='title="src/models/oauth_client.rs"'}

The derive implements `halogen::store::OauthStore` and `halogen::store::EnterpriseIdentityStore` over `OauthClient` and the models of `crate::models` named `OauthConsent`, `OauthAuthorizationCode`, `OauthToken` and `OauthIdentity`. `#[oauth(..)]` renames them with `consents`, `codes`, `tokens` and `identities`, and names the panel's user with `user` when it isn't `crate::models::User`.

The store keeps hashes of the codes and of the tokens' secrets, and rotates a refresh token in one transaction on the tokens' connection. It finds an [identity provider](enterprise.md)'s user by their verified address, so the user model derives `laravel::auth::MustVerifyEmail`, as [email verification](../users-and-access/email-verification.md) describes, or the derive doesn't compile.

## Find the endpoints

A client starts from the resource metadata's URL in the MCP server's authentication challenge, whose metadata names the authorization server. For Shop, `{panel}` is `/admin`.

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

A client may give the HTTPS URL of its Client ID Metadata Document as its ID. Halogen refuses a private address, a redirect and a response past the fetch's limits. The document lists one to ten redirect URIs, each HTTPS or HTTP on the loopback address, and the request's redirect URI must match one of them exactly. The consent page shows only the document's HTTPS links.

A client without a metadata document registers itself, under the same rule for its redirect URIs, once `Mcp::dynamic_client_registration` allows it. It's off by default. `Mcp::allowed_origins` admits browser origins beside the panel's own, and any other origin gets a `403`.

## Approve the requested access

The user passes the panel's access rule and any second factor that it asks for. The consent page names the client and its destination. It offers the requested scopes that the user's own [token](access.md#let-users-create-tokens) could hold, and the resources that the MCP server opens to the user, and leaves out the rest, since the client's token reaches that server alone. The user narrows the scopes and the resources before choosing **Allow** or **Deny**, and a scope or a resource that the page didn't offer counts for nothing.

In a panel with tenants, the user may also [limit the client to some of them](access.md#limit-a-token-to-some-tenants).

A consent covers the grant that it accepted, and more access asks again. The page then starts on the tenants that the user chose before. When they pick fewer, the client's tokens for the others stop, and when they pick more, a scope that the page doesn't list is asked for on its own. The user's policies apply on every call. The consent's response refuses framing and cross-site submissions.

## Exchange and refresh tokens

Clients take the authorization code flow with PKCE `S256`. A code lasts five minutes and works once. The authorization's response holds the issuer and echoes `state`, and the server refuses the implicit and password grants.

The `resource` parameter binds the opaque access token to the MCP server. An access token lasts an hour, and a refresh token 30 days, rotating on each use: a reused one revokes the user's tokens of that client. The panel has no `offline_access` scope.

The MCP server's [rate limits](mcp-server.md) count a client's calls by the user who connected it, so each of its users has a budget, and a refresh starts no other.

## Revoke a client

On the account page, the [AI access section](access.md#let-users-create-tokens) revokes a connection, with its consent and its tokens, and the client's next request gets a `401`. An admin whom the policy allows does the same on the member's record page. [Client events](access.md#follow-token-and-client-events) record grants, wider scopes and revocations, without the tokens' secrets.

## Make the endpoint reachable

For hosted clients, publish the HTTPS endpoint that the discovery metadata names, and keep `WWW-Authenticate` through the proxy. When a client fails to identify itself, check the metadata's response and compare the redirect URI exactly.

## See also

- How-to: [Give clients scoped access](access.md)
- How-to: [Let an identity provider grant access](enterprise.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
- Testing: [Test MCP](../testing/mcp.md)
