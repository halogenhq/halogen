---
title: Connect clients with OAuth
description: Connect AI clients through a Go panel’s OAuth server with PKCE, scoped consent, rotating refresh tokens and revocation.
type: how-to
related:
  - integrations/access
  - shared/connect-clients
  - integrations/enterprise
  - concepts/security
prerequisites:
  - integrations
---

Staff connect a client to the panel's [MCP server](mcp-server.md) by signing in and choosing what it may do. The panel issues the client's credentials for that server and keeps the consent on the user's account.

## Enable the authorization server

Run `laravel halogen:install --ai`, add the migrations that it prints to `migrations.All`, and migrate. `OAuth` turns the server on, beside the MCP server that its tokens reach:

::include[../../../go/examples/shop/docs/integrations/oauth/admin/panel.go#integrations/oauth/1]{meta='title="admin/panel.go"'}

The installer writes the server's value, which takes the prefix of its five tables' names:

::include[../../../go/examples/shop/admin/oauth.go#integrations/oauth/2]{meta='title="admin/oauth.go"'}

The tables keep the clients, the consents, the authorization codes, the tokens and the identities that an [identity provider](enterprise.md) vouches for. A code and a token's secret are stored as SHA-256 hashes, and a refresh token rotates in one transaction.

A panel without an MCP server has nothing for the tokens to reach, so its `Register` returns an error:

```text
halogen: the admin panel: its OAuth server issues tokens for an MCP server, which the panel has none of: add MCP(mcp.New()), or drop OAuth
```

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

A client may give the HTTPS URL of its Client ID Metadata Document as its ID. Halogen refuses a private address, a redirect and a response past the fetch's limits. The document lists one to ten redirect URIs, each HTTPS or HTTP on the loopback address, and the request's redirect URI must match one of them exactly. The consent page shows the document's HTTPS links alone.

A client without a metadata document registers itself, under the same rule for its redirect URIs, once `DynamicClientRegistration` on the server's value allows it. It's off by default. `mcp.New().AllowedOrigins` admits browser origins beside the panel's own, and any other origin gets a `403`.

## Approve the requested access

The user passes the panel's access rule and any second factor that it asks for. The consent page names the client and its destination. It offers the requested scopes that the user's own [token](access.md#let-users-create-tokens) could hold, and the resources that the MCP server opens to the user, and leaves out the rest, since the client's token reaches that server alone. The user narrows the scopes and the resources before choosing **Allow** or **Deny**, and a scope or a resource that the page didn't offer counts for nothing.

In a panel with tenants, the user may also [limit the client to some of them](access.md#limit-a-token-to-some-tenants).

A consent covers the grant that it accepted, and more access asks again. The page then starts on the tenants that the user chose before. When they pick fewer, the client's tokens for the others stop, and when they pick more, a scope that the page doesn't list is asked for on its own. The user's policies apply on every call. The consent's response refuses framing and cross-site submissions.

## Exchange and refresh tokens

Clients take the authorization code flow with PKCE `S256`. A code lasts five minutes and works once. The authorization's response holds the issuer and echoes `state`, and the server refuses the implicit and password grants.

The `resource` parameter binds the opaque access token to the MCP server of one panel. An access token lasts an hour, and a refresh token 30 days, rotating on each use: a reused one revokes the user's tokens of that client. The panel has no `offline_access` scope.

The token endpoint takes 60 requests a minute from a client and from an address, and registration ten from an address. Past a limit, it answers a `429` with `Retry-After`. The MCP server's [rate limits](mcp-server.md#limit-the-rate) count a client's calls by the user who connected it, so each of its users has a budget, and a refresh starts no other.

## Revoke a client

On the account page, the [AI access section](access.md#let-users-create-tokens) revokes a connection, with its consent and its tokens, and the client's next request gets a `401`. An admin whom the policy allows does the same on the member's View page. [Client events](access.md#follow-token-and-client-events) record grants, wider scopes and revocations, without the tokens' secrets.

## Make the endpoint reachable

For hosted clients, publish the HTTPS endpoint that the discovery metadata names, and keep `WWW-Authenticate` through the proxy. The issuer and the resource take the host of the request, which Laravel's `TrustHosts` middleware holds to your own hosts. When a client fails to identify itself, check the metadata's response and compare the redirect URI exactly.

## See also

- How-to: [Give clients scoped access](access.md)
- How-to: [Let an identity provider grant access](enterprise.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
- Shared: [Connect clients](../../shared/connect-clients.md)
