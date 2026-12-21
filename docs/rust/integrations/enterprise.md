---
title: Let an identity provider grant access
description: Trust an organization's identity provider to grant AI clients scoped access as the panel's existing users.
type: how-to
related:
  - integrations/oauth
  - integrations/access
  - reference/configuration
  - concepts/security
prerequisites:
  - integrations/oauth
---

Allow an organization's identity provider to grant a client access as an existing panel user. The panel needs its [OAuth server](oauth.md) before it trusts an identity assertion.

## Configure the trusted provider

The `halogen.mcp.enterprise` section binds the flow to a trusted issuer and key set, from the environment:

```ini {title=".env"}
HALOGEN_MCP_IDP_ISSUER=https://login.example.com
HALOGEN_MCP_IDP_JWKS_URI=https://login.example.com/.well-known/jwks.json
HALOGEN_MCP_IDP_ALGORITHMS=RS256,ES256
# For an issuer shared by several organizations:
HALOGEN_MCP_IDP_TENANT=acme
```

The issuer turns the grant on. `HALOGEN_MCP_IDP_JWKS_URI` is the public HTTPS address of its JWK set, and `HALOGEN_MCP_IDP_ALGORITHMS` lists the asymmetric algorithms that it may sign with, RS256 and ES256 unless set. An issuer that several organizations share also takes a tenant. An application may set the section in `src/app.rs` instead, with `config.section_mut::<halogen::ai::oauth::enterprise::EnterpriseAuthorization>()`.

A panel with an OAuth server reads the section as it boots. An issuer without its keys, or a shared-secret algorithm such as HS256, stops the boot:

```text
the panel at `/admin` can't boot:
- its OAuth server: HALOGEN_MCP_IDP_ISSUER names an identity provider without its keys: set HALOGEN_MCP_IDP_JWKS_URI
```

The panel finds an identity's user by their verified address, so the `OauthStore` derive needs a user model that derives `laravel::auth::MustVerifyEmail`, as [email verification](../../users-and-access/registration.md#email-verification) describes.

The authorization server's metadata lists the JWT bearer grant and the ID-JAG profile only while an issuer is set.

## Exchange the identity assertion

The client obtains an ID-JAG through its provider and sends it to the panel's token endpoint. The provider's approval replaces the consent page. The panel verifies that assertion, then issues its own access token for its MCP server.

Client setup and the token exchange belong to the shared [connection guide](../../shared/connect-clients.md). These settings decide whose assertions the panel accepts.

## Match the assertion to a user

An identity is an issuer, a tenant and a subject. The first assertion links it to the user whose verified address equals its `email`, when its `email_verified` is `true`, and later ones find that user by the link, whatever their address. An address that the provider didn't verify links no one. An assertion never creates an account.

The user must still pass the panel's access rule. A user whom the application shut out stays out, even when the identity provider approved the client.

## Check the assertion's claims

| Claim | Required value |
|---|---|
| `typ` | `oauth-id-jag+jwt` |
| Signature | A key of the trusted JWK set and an algorithm on the list |
| `iss`, `tenant` | The configured issuer and, when set, the tenant |
| `aud` | This panel's authorization server alone |
| `client_id` | The client at the token endpoint |
| `exp` | Unexpired, at most one hour ahead |
| `iat`, `nbf` | Not in the future |
| `jti` | Not used before |
| `resource` | The URL of the panel's MCP server, if supplied |
| `email`, `email_verified` | An address and `true`, for an identity that no user is linked to yet |

Time checks allow 60 seconds of skew. The panel remembers an assertion's `jti` until it expires, in the application's cache, so instances share a store such as `database` or `redis`. It caches the issuer's keys as well, and fetches them again for an unknown key at most once a minute. A signature that doesn't verify never falls back to the address.

## Restrict the granted scopes

The recognized scopes are `read`, `write`, `delete` and `actions`, each alone or for one resource, as `read:orders`. An assertion without a scope grants `read`. Unknown scopes are dropped, and a list with none recognized is refused.

The access token lasts one hour and has no refresh token. The client obtains another assertion to renew access. The resource's exposure and the user's policies still apply: Shop's staff can't delete an order, whatever scope the provider grants.

## Revoke the connection

The account page names the issuer of a connection that a provider granted. The user, or an admin whom the policy allows, revokes the panel's tokens there. Remove the permission at the identity provider too, or the client comes back with another assertion. [Security events](access.md#follow-token-and-client-events) record the connections and the refusals without the signed assertion.

`halogen::testing::FakeIdentityProvider` signs assertions in a test and gives the JWK set, which the HTTP client's fake serves.

## See also

- How-to: [Give clients scoped access](access.md)
- How-to: [Connect clients with OAuth](oauth.md)
- How-to: [Require verified email addresses](../../users-and-access/registration.md#email-verification)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
