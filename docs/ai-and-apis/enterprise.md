---
title: Let your identity provider grant access
description: Trust your organization's identity provider to decide which AI clients its people may use with the panel, with no consent screen per user.
type: how-to
related:
  - ai-and-apis/oauth
  - ai-and-apis/access
  - reference/configuration
  - production/security
prerequisites:
  - ai-and-apis/oauth
---

Let an organization that manages its staff's applications in its identity provider (IdP) decide there which AI clients may reach the panel, rather than each person consenting per client.

Before you start: [Connect AI clients with OAuth](oauth.md). Enterprise-managed authorization is one more grant on the same authorization server, behind the same scopes, policies and audience.

## Know how it works

The panel takes MCP's Enterprise-Managed Authorization extension (`io.modelcontextprotocol/enterprise-managed-authorization`, revision 2026-07-28), a profile of the IETF's Identity Assertion JWT Authorization Grant (ID-JAG):

1. A person signs in to an MCP client through the organization's IdP.
2. The client exchanges that sign-in at the IdP for an ID-JAG (RFC 8693). The IdP issues it only if the organization's policy lets that person use that client with this panel.
3. The client presents the ID-JAG at the panel's token endpoint, `{panel}/oauth/token`, with `grant_type=urn:ietf:params:oauth:grant-type:jwt-bearer` (RFC 7523).
4. The panel validates it, finds the user, and issues a short-lived access token for its MCP server.

No browser reaches the consent page: the IdP's policy is the grant.

## Trust one identity provider

The deploy names the one IdP it trusts, in the `halogen.mcp.enterprise` section of the configuration:

```ini {title=".env"}
HALOGEN_MCP_IDP_ISSUER=https://login.example.com
HALOGEN_MCP_IDP_JWKS_URI=https://login.example.com/.well-known/jwks.json
HALOGEN_MCP_IDP_ALGORITHMS=RS256,ES256
# For an issuer shared by several organizations:
HALOGEN_MCP_IDP_TENANT=acme
```

With no issuer set, the grant is off and an ID-JAG is refused. With it on, the server's metadata at `/.well-known/oauth-authorization-server{panel}` lists `urn:ietf:params:oauth:grant-type:jwt-bearer` in `grant_types_supported` and `urn:ietf:params:oauth:grant-profile:id-jag` in `authorization_grant_profiles_supported`; with it off, neither.

## Know what's checked

A rejected assertion issues no token. Validation checks:

- the header's `typ` is `oauth-id-jag+jwt`;
- the signature verifies against the issuer's key set, with one of the allowed algorithms, RS256 and ES256 by default, with asymmetric algorithms alone. The panel fetches the key set with a dedicated HTTP client and caches it;
- `iss` is the trusted issuer, with its `tenant` claim for an issuer shared by several organizations;
- `aud` names this panel's authorization server alone;
- `client_id` is the client that authenticated at the token endpoint, as registered or by its metadata document;
- `exp` hasn't passed and is at most an hour away; `iat` and `nbf` aren't in the future. Validation allows 60 seconds of clock skew. Each `jti` is accepted once, remembered until its `exp`;
- `resource`, when present, is this panel's MCP URL; when absent, the grant applies to that MCP server, the panel's one resource.

## Read a refusal

| OAuth error | Cause |
|---|---|
| `unsupported_grant_type` | No trusted issuer is configured |
| `invalid_grant` | An assertion fails signature, claim, audience, expiry or replay checks |
| `invalid_scope` | None of the supplied scopes is recognized |
| `access_denied` | No existing verified user matches, or the panel refuses that user |
| `temporarily_unavailable` | The provider's keys can't be fetched; the endpoint answers `503` |

The other refusals answer `400`. Configure an HTTPS JWK-set URL on a public address. A configuration with an issuer but no JWK set, or a shared-secret signing algorithm, is rejected.

## Link the user

The issuer, tenant and assertion's `sub` link to an existing user of the panel. The first time, the `email` claim must match a user whose email is verified, and the link is kept from then on. A subject that matches no user is refused, and the panel never creates one. The panel's own entry check then runs, as it does at sign-in, so a user the panel keeps out gets nothing.

## Know what's granted

The ID-JAG's `scope` is read as the panel's scopes, `read`, `write`, `delete` and `actions`, and unknown ones are dropped. An absent scope grants `read`; a scope list containing no known scopes is refused. The response names what was granted. The access token lives one hour, its audience is the panel's MCP URL, and it comes with no refresh token: the client asks the IdP for a new ID-JAG.

The user's policies cap whatever the IdP grants. An ID-JAG that carries `delete` for a member of the staff still can't delete an order, because `OrderPolicy` lets only admins delete.

## Revoke a connection

The account page's **AI access** section lists the connection among the connected clients, marked with its IdP, and **Revoke**, by the user or an admin, revokes its tokens. Whether the IdP issues another ID-JAG is the IdP's policy.

A grant dispatches `AiClientAuthorized` with the issuer, and a refused ID-JAG dispatches `AiGrantRefused` with the issuer and the reason, never the assertion. The token endpoint's throttles apply.

## Troubleshooting

### Every assertion gets `invalid_grant`

Check the clock of the server against the IdP's: an assertion whose `exp` has passed is refused. Then check that `HALOGEN_MCP_IDP_ALGORITHMS` names the algorithm the IdP signs with, and that the IdP sets `aud` to the panel's authorization server.

### A person who exists gets `invalid_grant`

Their account isn't linked yet and their email isn't verified, or the IdP's `email` claim differs from the panel's address. Verify the address, or make the two agree.

## See also

- Guide: [Connect AI clients with OAuth](oauth.md)
- Guide: [Give AI clients access](access.md)
- Reference: [Configuration and environment](../reference/configuration.md)
- Reference: [Security](../production/security.md)
