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

Staff connect a client to the panel's [MCP server](mcp-server.md) or its [HTTP API](http-api.md) by signing in and choosing what it may do. The panel issues the client a token for the one server that it asked for, and keeps the consent on the user's account, one for each server.

## Enable the authorization server

Run `laravel halogen:install --ai` and apply the migrations. `Panel::oauth::<OauthClient>()` turns the server on and names the store of its tables. It issues tokens for the panel's MCP server and its HTTP API alike:

::include[../../../rust/examples/shop/docs/integrations/src/oauth.rs#integrations/oauth/1]{meta='title="src/admin/mod.rs"'}

The generated `OauthClient` keeps the client's ID, its name, its optional links, its redirect URIs and whether it registered itself. It derives `halogen::OauthStore` after its `#[model(..)]`:

::include[../../../rust/examples/shop/src/models/oauth_client.rs#integrations/oauth/2]{meta='title="src/models/oauth_client.rs"'}

The derive implements `halogen::store::OauthStore` and `halogen::store::EnterpriseIdentityStore` over `OauthClient` and the models of `crate::models` named `OauthConsent`, `OauthAuthorizationCode`, `OauthToken` and `OauthIdentity`. `#[oauth(..)]` renames them with `consents`, `codes`, `tokens` and `identities`, and names the panel's user with `user` when it isn't `crate::models::User`.

The store keeps hashes of the codes and of the tokens' secrets, and rotates a refresh token in one transaction on the tokens' connection. It finds an [identity provider](enterprise.md)'s user by their verified address, so the user model derives `laravel::auth::MustVerifyEmail`, as [email verification](../users-and-access/email-verification.md) describes, or the derive doesn't compile.

A panel with neither an MCP server nor an HTTP API has nothing for the tokens to reach, and fails its boot check:

```text
its OAuth server issues tokens for an MCP server or an HTTP API, which the panel has neither of: add `.mcp(Mcp::new())` or `.api(Api::new())`, or drop `.oauth::<S>()`
```

## Find the endpoints

A client starts from the resource metadata's URL in a server's authentication challenge. The metadata names the server's URL and the authorization server. For Shop, `{panel}` is `/admin`.

| Route | Purpose |
|---|---|
| `/.well-known/oauth-authorization-server{panel}` | The authorization server's metadata |
| `/.well-known/oauth-protected-resource{panel}/mcp` | The MCP server's metadata |
| `/.well-known/oauth-protected-resource{panel}/api` | The HTTP API's metadata |
| `{panel}/oauth/authorize` | Sign-in and consent |
| `{panel}/oauth/token` | Code exchange and refresh |
| `{panel}/oauth/revoke` | Revocation |
| `{panel}/oauth/register` | Optional dynamic client registration |

In a panel with tenants, each tenant's MCP server and API have metadata of their own, such as `/.well-known/oauth-protected-resource/admin/{tenant}/mcp`, which names that URL, since a client checks that the metadata names the URL that it called. [Connect clients](../../shared/connect-clients.md) covers discovery and the clients' configuration.

## Identify the client

A client may give the HTTPS URL of its Client ID Metadata Document as its ID. Halogen refuses a private address, a redirect and a response past the fetch's limits. The document lists one to ten redirect URIs, each HTTPS or HTTP on the loopback address, and the request's redirect URI must match one of them exactly. The consent page shows only the document's HTTPS links.

A client without a metadata document registers itself, under the same rule for its redirect URIs, once `Panel::dynamic_client_registration` allows it. It's off by default, and the boot check refuses it without `Panel::oauth`. `Mcp::allowed_origins` admits browser origins at the MCP server beside the panel's own, and any other origin gets a `403`.

## Approve the requested access

The user passes the panel's access rule and any second factor that it asks for. The consent page names the client, its destination and the server that it asks for, such as **MCP server** or **HTTP API**. It offers the requested scopes that the user's own [token](access.md#let-users-create-tokens) could hold, and the resources that this server opens to the user: the MCP server's are those of each resource's `fn ai`, and the API's those of its `fn api`. The user narrows the scopes and the resources before choosing **Allow** or **Deny**, and a scope or a resource that the page didn't offer counts for nothing.

In a panel with tenants, the user may also [limit the client to some of them](access.md#limit-a-token-to-some-tenants).

A consent covers the grant that it accepted, and more access asks again. The page then starts on the tenants that the user chose before. When they pick fewer, the client's tokens for the others stop, and when they pick more, a scope that the page doesn't list is asked for on its own. The user's policies apply on every call. The consent's response refuses framing and cross-site submissions.

## Keep a consent per server

The authorization request's `resource` names the URL that the token is for (RFC 8707), one of those where the user may call:

| `resource` | The token works |
|---|---|
| `{panel}/mcp` | At the MCP server, and under each tenant that its grant reaches |
| `{panel}/api` | At the API, in a panel without tenants |
| `{panel}/{tenant}/mcp` | At that tenant's MCP server alone |
| `{panel}/{tenant}/api` | At that tenant's API alone |

The tenant's URLs are those of the tenants that the user belongs to. Any other `resource` sends the browser back to the client with `invalid_target`, so a request never learns which tenants exist.

The user's consent belongs to one server, the MCP server or the API, whichever of its URLs the client asked for. A consent to the MCP server opens nothing at the API, which asks on its own page. That page shows **Allowed before** under the scopes that the client holds at the other server. A code for a tenant's URL works in that tenant alone, and a consent that leaves the tenant out asks again.

## Exchange and refresh tokens

Clients take the authorization code flow with PKCE `S256`. A code lasts five minutes and works once. The authorization's response holds the issuer and echoes `state`, and the server refuses the implicit and password grants.

The code's exchange sends the authorization request's `resource` again, and any other gets `invalid_target`. The opaque access token is bound to that URL, and every other server answers it with a `401`. An access token lasts an hour, and a refresh token 30 days, rotating on each use: a reused one revokes the user's tokens of that client. A refreshed token keeps its URL, and a refresh that names another gets `invalid_target`. The panel has no `offline_access` scope.

The MCP server's and the API's [rate limits](mcp-server.md#limit-the-rate) count a client's calls by the user who connected it, so each of its users has a budget, and a refresh starts no other.

## Revoke a client

On the account page, the [AI access section](access.md#let-users-create-tokens) lists each connected client once, with what it may do at each server. **Revoke** removes its consents and its tokens, and the client's next request gets a `401`. An admin whom the policy allows does the same on the member's record page. [Client events](access.md#follow-token-and-client-events) record grants, wider scopes and revocations, without the tokens' secrets.

## Make the endpoint reachable

For hosted clients, publish the HTTPS endpoint that the discovery metadata names, and keep `WWW-Authenticate` through the proxy. When a client fails to identify itself, check the metadata's response and compare the redirect URI exactly.

## See also

- How-to: [Give clients scoped access](access.md)
- How-to: [Let an identity provider grant access](enterprise.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
- Testing: [Test MCP](../testing/mcp.md)
