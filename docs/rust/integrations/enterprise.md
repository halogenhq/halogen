---
title: Let an identity provider grant access
description: Configure enterprise-managed authorization so a trusted identity provider grants AI clients scoped access to existing panel users.
type: how-to
related:
  - integrations/oauth
  - integrations/access
  - reference/configuration
  - concepts/security
prerequisites:
  - integrations/oauth
---

Allow an organization's identity provider to grant a client access as an existing panel user. Configure the panel's [OAuth store](oauth.md) before trusting identity assertions.

## Configure the trusted provider

The `halogen.mcp.enterprise` settings bind the flow to a trusted issuer and key set:

```ini {title=".env"}
HALOGEN_MCP_IDP_ISSUER=https://login.example.com
HALOGEN_MCP_IDP_JWKS_URI=https://login.example.com/.well-known/jwks.json
HALOGEN_MCP_IDP_ALGORITHMS=RS256,ES256
# For an issuer shared by several organizations:
HALOGEN_MCP_IDP_TENANT=acme
```

The issuer enables enterprise authorization. Supply a public HTTPS JWK-set URL and permitted asymmetric algorithms; defaults are RS256 and ES256. A shared issuer can also require a tenant. Missing key configuration and shared-secret algorithms are rejected.

The authorization metadata advertises the JWT bearer grant and ID-JAG profile only when this configuration is enabled. Keep the issuer URL aligned with the identity provider's assertion issuer.

## Exchange the identity assertion

The client obtains an ID-JAG through its provider and submits it to the panel's OAuth token endpoint. Provider approval replaces the individual consent page. The panel verifies that assertion before issuing its own audience-bound access token.

Client setup and the token exchange belong to the shared [connection guide](../../shared/connect-clients.md). These server settings determine whose assertions the panel accepts.

## Match the assertion to a user

Identity consists of issuer, tenant and subject. A stored identity link resolves to the panel user. Establishing that link requires an `email` matching an existing account with a verified address, and an `email_verified` claim of `true`: an address that the provider didn't verify links no one. An assertion never creates a panel account.

The resolved user must still pass panel admission. Disabled access in the application therefore remains a refusal even when the identity provider approved the client.

## Check the assertion's claims

| Claim | Required value |
|---|---|
| `typ` | `oauth-id-jag+jwt` |
| Signature | Trusted JWK and permitted asymmetric algorithm |
| `iss`, `tenant` | Configured issuer and optional tenant |
| `aud` | This panel's authorization-server identifier |
| `client_id` | Client identified at token exchange |
| `exp` | Unexpired, at most one hour ahead |
| `iat`, `nbf` | Not in the future |
| `jti` | Not used before |
| `resource` | Panel MCP URL, if supplied |
| `email`, `email_verified` | An address and `true`, for an identity not yet linked |

Time checks allow 60 seconds of skew. The server remembers assertion IDs until expiry to reject replay and caches issuer keys. Unknown or invalid signatures don't fall back to email authentication.

## Restrict the granted scopes

Recognized scopes are `read`, `write`, `delete` and `actions`, including resource-qualified forms. Missing scope grants Read. Unknown scope entries are discarded; an explicit list with none recognized is refused.

The access token lasts one hour and has no refresh token. The client obtains another assertion to renew access. Resource exposure and user policies remain in force; Shop staff cannot delete orders through an identity-provider Delete grant.

## Revoke the connection

The account page identifies provider-managed connections. The user or an authorized admin can revoke the panel tokens. Also remove the identity-provider permission when the client must not obtain another assertion. Security events identify refusals and connections without recording the signed assertion.

## See also

- How-to: [Give clients scoped access](access.md)
- Reference: [Configuration](../reference/configuration.md)
- Explanation: [Security boundaries](../concepts/security.md)
- Testing: [Test MCP](../testing/mcp.md)
