---
title: OAuth
description: Let users authorize clients for MCP or the HTTP API and connect an enterprise identity provider.
type: how-to
related:
  - integrations/access
  - integrations/mcp-server
  - integrations/http-api
  - reference/configuration
prerequisites:
  - integrations
---

Use OAuth to let a client request access in the user's browser and receive a token for one server.

::include[../../rust/examples/shop/docs/integrations/src/oauth.rs#integrations/oauth/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/integrations/oauth/admin/panel.go#integrations/oauth/1]{meta='title="admin/panel.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Authorization server | `Panel::oauth` | `Panel.OAuth` | Registers one store for MCP and the HTTP API. |
| Dynamic registration | `Panel::dynamic_client_registration` | `OAuthServer.DynamicClientRegistration` | Lets clients register without a metadata document. Off by default. |

## Enable the authorization server

Run `laravel halogen:install --ai`. Enable at least one of [MCP](mcp-server.md) and the [HTTP API](http-api.md). The panel checks this at boot.

:::rust
Migrate the generated models. `OauthClient` derives `halogen::OauthStore`. Its user model must implement `laravel::auth::MustVerifyEmail`. Use the `#[oauth]` arguments `user`, `consents`, `codes`, `tokens` and `identities` to substitute your own models.
:::

:::go
Add the printed migration entries to `All` in `database/migrations/migrations.go` and run `laravel migrate`. Give `ai.NewOAuthServer` the common table prefix. An enterprise provider requires a user type that implements `auth.MustVerifyEmail`.
:::

::include[../../rust/examples/shop/src/models/oauth_client.rs#integrations/oauth/2]{meta='title="src/models/oauth_client.rs"'}

::include[../../go/examples/shop/admin/oauth.go#integrations/oauth/2]{meta='title="admin/oauth.go"'}

The store keeps clients, consents, authorization codes, tokens and linked identities. Codes and token secrets are stored as hashes.

## Identify the client

Start from `resource_metadata` in the server's `401` challenge. For Shop, the authorization server document lives at `/.well-known/oauth-authorization-server/admin`. Publish the HTTPS URLs in the metadata and preserve `WWW-Authenticate` through your proxy.

Use the HTTPS URL of the client's metadata document as `client_id`. Serve it directly from a public address, within five seconds and 5 KiB. Its `client_id` must match the URL. Omit client secrets. The panel caches the document for one hour by default, or the requested maximum age within five minutes to one day.

Supply one to ten redirect URIs without fragments. Use HTTPS except for HTTP loopback addresses.

Clients without a document can use `POST /admin/oauth/register` if you enable dynamic registration. The same redirect restrictions apply.

## Keep a consent per server

1. Send the browser to `/admin/oauth/authorize` with `response_type=code`, the client ID, an exact redirect URI, `state`, requested `scope`, `resource` and a PKCE challenge using `S256`.
2. The user signs in and reviews the client, redirect URI and server. They can narrow the offered scopes, resources and tenants before choosing **Allow**. Additional access prompts again. **Allow** requires a [recent confirmation](../users-and-access/profile.md#password-confirmation). A user [impersonating a colleague](../users-and-access/impersonation.md) gets `403`.
3. Check the returned `state` and issuer. Exchange the code at `POST /admin/oauth/token` with the verifier and the same `resource`. A code lasts five minutes. Even a failed exchange consumes it.

Set `resource` to the full server URL, such as `https://shop.example.com/admin/mcp`. MCP consent grants nothing at `/admin/api`. An unknown target yields `invalid_target`.

In a tenant panel, request `/admin/{tenant}/api` or `/admin/{tenant}/mcp` for one tenant. A token for `/admin/mcp` works at each tenant's MCP URL within the grant. Narrowing tenant access revokes affected tokens.

## Renew or revoke access

Access tokens last one hour. Refresh tokens last 30 days and rotate on use. Save the replacement before refreshing again. Reuse revokes the user's tokens for that client. A refresh can narrow scopes and must keep the same target.

Clients can revoke their own token at `POST /admin/oauth/revoke`. **Revoke** on the [account page](access.md#let-users-create-tokens) removes the client's consents and tokens across servers.

The token and revocation endpoints each allow 60 requests per minute per network. The token endpoint also limits each client to 60. Registration allows ten per minute per network. On `429`, wait the number of seconds in `Retry-After`.

## Enterprise identity providers [#enterprise]

An identity provider can authorize a client for the panel's MCP URL. Set the issuer to enable this flow. Supply its public HTTPS key set and restrict a shared issuer to your tenant. The algorithms shown are the defaults.

```ini {title=".env"}
HALOGEN_MCP_IDP_ISSUER=https://login.example.com
HALOGEN_MCP_IDP_JWKS_URI=https://login.example.com/.well-known/jwks.json
HALOGEN_MCP_IDP_ALGORITHMS=RS256,ES256
HALOGEN_MCP_IDP_TENANT=acme
```

:::rust
You can also configure `halogen::ai::oauth::enterprise::EnterpriseAuthorization` through the application's `section_mut`.
:::

Send `grant_type=urn:ietf:params:oauth:grant-type:jwt-bearer`, `client_id` and the signed ID-JAG as `assertion` to the token endpoint.

The assertion needs type `oauth-id-jag+jwt`, the configured issuer and tenant, this authorization server as sole audience, the requesting `client_id` and a unique `jti`. If supplied, `resource` must name the panel's MCP server.

Limit expiry to one hour. The server allows 60 seconds of clock skew when checking `exp`, `iat` and `nbf`. Share the replay cache across instances.

The server checks the signature against the configured algorithms and keys.

The first assertion needs `email_verified=true` and an existing user with that verified address. Later assertions match issuer, tenant and subject. An omitted scope grants `read`. Unknown scopes drop out and a wholly unknown list fails.

The client gets a one-hour token without a refresh token. To disconnect it permanently, revoke access both in the panel and at the provider.
