---
title: Connect clients with OAuth
description: Connect AI clients and scripts through the panel’s OAuth server, with PKCE, a consent per server, tokens bound to one URL and revocation.
type: how-to
related:
  - integrations/access
  - shared/connect-clients
  - integrations/enterprise
  - concepts/security
prerequisites:
  - integrations
---

Staff connect a client to the panel's [MCP server](mcp-server.md) or its [HTTP API](http-api.md) by signing in and choosing what it may do. The panel issues the client a token for the one server URL that it asked for. It keeps the user's consent per client and server, and the user revokes it on the account page.

## Enable the authorization server

Run `laravel halogen:install --ai` and apply the migrations. Beside the personal access tokens' store, it writes the models and the migration of the OAuth server's five tables. `Panel::oauth::<OauthClient>()` turns the server on and names its store. The one server issues tokens for the panel's MCP server and its HTTP API:

::include[../../../rust/examples/shop/docs/integrations/src/oauth.rs#integrations/oauth/1]{meta='title="src/admin/mod.rs"'}

The generated `OauthClient` keeps the client's ID, its name, its optional links, its redirect URIs and whether it registered itself. It derives `halogen::OauthStore` after its `#[model(..)]`:

::include[../../../rust/examples/shop/src/models/oauth_client.rs#integrations/oauth/2]{meta='title="src/models/oauth_client.rs"'}

The derive implements `halogen::store::OauthStore` and `halogen::store::EnterpriseIdentityStore` over `OauthClient` and the models of `crate::models` named `OauthConsent`, `OauthAuthorizationCode`, `OauthToken` and `OauthIdentity`. `#[oauth(..)]` names other models with `consents`, `codes`, `tokens` and `identities`, and the panel's user with `user` when it isn't `crate::models::User`. A consent's row keeps its server's URL in `resource`.

The store keeps the SHA-256 hashes of the codes and of the tokens' secrets, never the secrets, and rotates a refresh token in one transaction. It finds an [identity provider](enterprise.md)'s user by a verified email address, so the user model implements `laravel::auth::MustVerifyEmail`, as [email verification](../../users-and-access/registration.md#email-verification) describes, or the derive doesn't compile.

A panel with neither an MCP server nor an HTTP API has nothing for the tokens to reach, and fails its boot check:

```text
its OAuth server issues tokens for an MCP server or an HTTP API, which the panel has neither of: add `.mcp(Mcp::new())` or `.api(Api::new())`, or drop `.oauth::<S>()`
```

## Find the endpoints

A client starts from the metadata URL in a server's `401` challenge. The protected resource's metadata names the server's URL and the authorization server. For Shop, `{panel}` is `/admin`.

| Route | Purpose |
|---|---|
| `/.well-known/oauth-authorization-server{panel}` | The authorization server's metadata |
| `/.well-known/oauth-protected-resource{panel}/mcp` | The MCP server's metadata |
| `/.well-known/oauth-protected-resource{panel}/api` | The HTTP API's metadata |
| `{panel}/oauth/authorize` | Sign-in and consent |
| `{panel}/oauth/token` | Code exchange and refresh |
| `{panel}/oauth/revoke` | Revocation |
| `{panel}/oauth/register` | Optional dynamic client registration |

In a panel with tenants, the API answers under each tenant alone. Each tenant's MCP server and API have metadata of their own, such as `/.well-known/oauth-protected-resource/admin/{tenant}/mcp`, which names that URL, since a client checks that the metadata names the URL that it called. [Connect an MCP client](../../shared/connect-clients.md) covers discovery and the clients' configuration.

The token and revocation endpoints take 60 requests a minute from a network, an IPv4 address or an IPv6 `/64`, and the token endpoint takes 60 from each client too. Registration takes ten a minute from a network. Past a limit, an endpoint answers `429` with `Retry-After`.

## Identify the client

A client gives the HTTPS URL of its Client ID Metadata Document as its `client_id`, and the panel fetches the document. Every client is public: it holds no secret, and PKCE binds its code. The panel refuses a document:

- At a private address, or behind a redirect.
- Larger than 5 KiB, or slower than five seconds.
- Whose `client_id` isn't the URL it came from.
- That holds a client secret, or names an authentication method that rests on one.
- Without one to ten redirect URIs, each HTTPS or HTTP on the loopback address, with no fragment.

The authorization request's redirect URI must equal one of the document's exactly. The panel caches a document for as long as its `Cache-Control` says, from five minutes to a day, or an hour without one. The consent page shows the document's links only when they're HTTPS.

A client without a metadata document registers itself at `{panel}/oauth/register` (RFC 7591), under the same rule for its redirect URIs, once `Panel::dynamic_client_registration` allows it. Registration is off by default, since nobody vouches for a registered client, and the boot check refuses it without `Panel::oauth`.

`Mcp::allowed_origins` admits browser origins at the MCP server beside the panel's own, and any other origin gets a `403`.

## Approve the requested access

The user signs in, and passes the panel's access rule and any second factor that it asks for. The consent page names the client with its host, the redirect URI and the server that it asks for, such as **MCP server** or **HTTP API**. It offers the requested scopes that the user's own [token](access.md#let-users-create-tokens) could hold, and the resources that this server opens to the user: the MCP server's are those of each resource's `fn ai`, and the API's those of its `fn api`. The user narrows the scopes and the resources before choosing **Allow** or **Deny**. A scope or a resource that the page didn't offer counts for nothing.

In a panel with tenants, the user may also [limit the client to some of them](access.md#limit-a-token-to-some-tenants).

A consent covers the grant that it accepted, so a request for more access shows the page again. The page then starts on the tenants that the user chose before. When the user picks fewer, the panel revokes the client's tokens, which reach the tenants taken away. When they pick more, a scope that the page didn't show doesn't follow the client to the added tenants, and the client asks for it again.

The user's policies apply on every call. The page holds the authorization request for ten minutes, and its responses refuse framing and cross-site submissions.

## Keep a consent per server

The authorization request's `resource` names the URL that the token is for (RFC 8707), one of those where the user may call:

| `resource` | The token works |
|---|---|
| `{panel}/mcp` | At the MCP server, and under each tenant that its grant reaches |
| `{panel}/api` | At the API, in a panel without tenants |
| `{panel}/{tenant}/mcp` | At that tenant's MCP server alone |
| `{panel}/{tenant}/api` | At that tenant's API alone |

The tenant URLs are those of the tenants that the user belongs to. A request without a `resource`, or with any other, sends the browser back to the client with `invalid_target`, so a request never learns which tenants exist.

The consent belongs to one server, the MCP server or the API, whichever of its URLs the client asked for. A consent to the MCP server opens nothing at the API, which asks on its own page. That page marks **Allowed before** on each scope that the client already holds at one of the panel's servers. A code for a tenant's URL works in that tenant alone, and a consent that leaves the tenant out shows the page again. An [identity provider](enterprise.md)'s grant is for the MCP server at the panel's URL alone.

## Exchange and refresh tokens

Clients take the authorization code flow with PKCE `S256`. A code lasts five minutes and works once, and a failed exchange spends it too. The authorization's response holds the issuer and echoes `state`. The server refuses the implicit and password grants, and has no `offline_access` scope.

The code's exchange sends the authorization request's `resource` again. Without it the exchange gets `invalid_request`, and with another it gets `invalid_target`. The opaque access token is bound to that URL, and every other server answers it with a `401`.

An access token lasts an hour. A refresh token lasts 30 days and rotates on each use: a reused one revokes the user's tokens of that client. A refreshed token keeps its URL, and a refresh that names another gets `invalid_target`. A refresh's `scope` may narrow the grant, never widen it.

Each token stands on its consent. A token issued while the user revokes or narrows the consent is revoked at once, and the request gets `invalid_grant`.

The MCP server's and the API's [rate limits](mcp-server.md#limit-the-rate) count a client's calls by the user who connected it, so each of its users has a budget, and a refresh starts no other.

## Revoke a client

On the account page, the [AI access section](access.md#let-users-create-tokens) lists each connected client once, with what it may do at each server. **Revoke** removes its consents and its tokens, and the client's next request gets a `401`. An admin whom `UserPolicy::revoke_ai_access` allows does the same on the member's record page. [Client events](access.md#follow-token-and-client-events) record grants, wider scopes and revocations, without the tokens' secrets.

A client revokes a token of its own at `{panel}/oauth/revoke` (RFC 7009). The endpoint answers `200` for a token that it doesn't know or that another client holds.

## Make the endpoint reachable

For hosted clients, publish the HTTPS endpoint that the discovery metadata names, and keep `WWW-Authenticate` through the proxy. The issuer and the servers' URLs carry the scheme and the host that the application sees, so [trust the proxy and list your hosts](../deployment/deployment.md#trust-the-load-balancer-and-the-hosts). When a client fails to identify itself, check its metadata document's response and compare the redirect URI exactly.

## See also

- How-to: [Give clients scoped access](access.md)
- How-to: [Let an identity provider grant access](enterprise.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
- Testing: [Test the MCP server](../testing/mcp.md)
