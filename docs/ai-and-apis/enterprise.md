---
title: Let your identity provider grant access
description: Configure enterprise-managed authorization so a trusted identity provider grants AI clients scoped access to existing panel users.
type: how-to
related:
  - ai-and-apis/oauth
  - ai-and-apis/access
  - reference/configuration
  - production/security
prerequisites:
  - ai-and-apis/oauth
---

Let your organization's identity provider decide which AI clients staff may connect to the panel.

Before you start: [Connect AI clients with OAuth](oauth.md). Enterprise-managed authorization uses the same token endpoint, audience and scopes.

## Configure the trusted provider

Set the identity provider in the `halogen.mcp.enterprise` configuration section:

```ini {title=".env"}
HALOGEN_MCP_IDP_ISSUER=https://login.example.com
HALOGEN_MCP_IDP_JWKS_URI=https://login.example.com/.well-known/jwks.json
HALOGEN_MCP_IDP_ALGORITHMS=RS256,ES256
# For an issuer shared by several organizations:
HALOGEN_MCP_IDP_TENANT=acme
```

`HALOGEN_MCP_IDP_ISSUER` enables the grant. Configure its public HTTPS JWK-set URL and allowed asymmetric signing algorithms; RS256 and ES256 are the defaults. Set `HALOGEN_MCP_IDP_TENANT` when a shared issuer serves several organizations. An issuer without a JWK set, or an algorithm using a shared secret, is a configuration error.

While enabled, `/.well-known/oauth-authorization-server{panel}` advertises `urn:ietf:params:oauth:grant-type:jwt-bearer` in `grant_types_supported` and `urn:ietf:params:oauth:grant-profile:id-jag` in `authorization_grant_profiles_supported`. Without an issuer, neither is advertised and assertions are refused.

## Exchange the identity assertion

The panel implements MCP's Enterprise-Managed Authorization extension, `io.modelcontextprotocol/enterprise-managed-authorization`, revision 2026-07-28. Its ID-JAG flow is:

1. The person signs in to an MCP client through the organization's identity provider.
2. The client exchanges that sign-in for an Identity Assertion JWT Authorization Grant (ID-JAG), using RFC 8693. The provider's policy decides whether to issue it for this user, client and panel.
3. The client presents the assertion at `{panel}/oauth/token` with `grant_type=urn:ietf:params:oauth:grant-type:jwt-bearer`, the RFC 7523 grant type.
4. The panel validates the assertion, resolves the user and issues an access token for its MCP endpoint.

The provider's authorization replaces individual consent, so this flow does not open the panel's consent page.

## Match the assertion to a user

The identity consists of the issuer, tenant and assertion's `sub`. A stored identity link resolves directly to its panel user. To establish that link, the assertion's `email` must match an existing user with a verified address. The panel never creates an account from an assertion.

The panel entry rule then checks the resolved user. An identity-provider grant cannot admit someone whom the panel denies.

## Check the assertion's claims

Before issuing a token, the panel verifies:

| Claim or header | Requirement |
|---|---|
| `typ` | `oauth-id-jag+jwt` |
| Signature | A trusted JWK and an allowed asymmetric algorithm |
| `iss`, `tenant` | The configured issuer and, when configured, tenant |
| `aud` | This panel's authorization-server identifier alone |
| `client_id` | The client identified at the token endpoint, by registration or metadata document |
| `exp` | Unexpired and at most one hour away |
| `iat`, `nbf` | Not in the future |
| `jti` | Unused; the server remembers it until expiry |
| `resource` | The panel's MCP URL, when present |

Time validation allows 60 seconds of clock skew. A dedicated HTTP client fetches the issuer's keys, which are cached. An omitted `resource` applies to the panel's MCP server, its single resource.

## Restrict the granted scopes

The assertion's `scope` supplies `read`, `write`, `delete` and `actions`, including resource-qualified scopes. Unknown scopes are discarded. An absent scope grants `read`; a supplied list containing no recognized scopes is refused. The response states the resulting grant.

The access token lasts one hour and has the panel's MCP URL as its audience. It has no refresh token: the client must obtain another ID-JAG from the provider.

The user's policies still apply to calls. Shop's staff cannot delete orders even when the assertion grants `delete`.

## Revoke the connection

The account page lists the connection under **AI access**, marked with its identity provider. The user or an authorized admin can choose **Revoke** to invalidate its tokens. The identity provider decides whether to issue another assertion.

Successful grants dispatch `AiClientAuthorized` with the issuer. Refusals dispatch `AiGrantRefused` with the issuer and reason, without recording the assertion. Token-endpoint throttles apply to this flow.

## Troubleshooting

### The token endpoint refuses the assertion

Use the OAuth error to identify the failed stage:

| Error | Status | Cause |
|---|---|---|
| `unsupported_grant_type` | `400` | No trusted issuer is configured |
| `invalid_grant` | `400` | Signature, claims, audience, expiry or replay validation failed |
| `invalid_scope` | `400` | No supplied scope is recognized |
| `access_denied` | `400` | No verified user matches, or the panel denies entry |
| `temporarily_unavailable` | `503` | The provider's keys cannot be fetched |

### Every assertion gets `invalid_grant`

Check server and provider clocks, the signing algorithm in `HALOGEN_MCP_IDP_ALGORITHMS`, and the audience. The audience must identify the panel's authorization server, rather than its MCP resource URL.

### An existing user gets `access_denied`

For an unlinked identity, verify that the assertion's email matches the user's verified address. For a linked identity, check the panel entry rule.

## See also

- Guide: [Connect AI clients with OAuth](oauth.md)
- Guide: [Give AI clients access](access.md)
- Reference: [Configuration and environment](../reference/configuration.md)
- Reference: [Security](../production/security.md)
