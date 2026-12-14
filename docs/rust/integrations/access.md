---
title: Give clients scoped access
description: Create scoped personal access tokens for AI clients, choose their lifetime and resources, and revoke them from the account page.
type: how-to
related:
  - integrations/oauth
  - integrations/mcp-server
  - users-and-access/profile
  - testing/mcp
prerequisites:
  - integrations
---

Give a client a personal access token that can read orders and products. Its owner keeps control of the grant and can revoke it from their account. See [APIs and AI](index.md) for how a resource, token and user policy limit each request.

## Register the token store

Run `laravel halogen:install --ai` and apply the migrations. In `panel`, register `AccessToken` and the two resources. Import `laravel::time::ToSpan` to set the lifetime with `30.days()`.

::include[../../../rust/examples/shop/src/docs/integrations/access.rs#integrations/access/1]{meta='title="src/admin/mod.rs"'}

`Mcp::token_prefix` changes the default `halogen_` prefix to `shop_`. `Mcp::max_token_lifetime` lowers the maximum from 90 to 30 days. Every token expires, even when the user leaves the maximum in place.

The generated `AccessToken` model maps to `halogen_access_tokens`. `#[halogen::access_token(user = User)]` implements `AccessTokenStore` for Shop's user type.

::include[../../../rust/examples/shop/src/models/access_token.rs#integrations/access/2]{meta='title="src/models/access_token.rs"'}

The row holds a ULID, owner, name, SHA-256 hash and `Json<Grant>`. The model skips `token_hash` during serialization. Separate timestamps track expiry, last use and revocation. Halogen records use at most once a minute. Deleting a user removes their tokens.

## Choose the scopes

| Scope | Operation |
|---|---|
| `Scope::Read` | Describe, list, read and search |
| `Scope::Write` | Create and update |
| `Scope::Delete` | Delete |
| `Scope::Actions` | Run actions |

The `read_orders` helper returns a `Grant` with one scope. `only` limits it to two resource slugs.

::include[../../../rust/examples/shop/src/docs/integrations/access.rs#integrations/access/3]{meta='title="src/admin/ai_access.rs"'}

The grant contains `read:orders` and `read:products`. A bare `read` covers all resources. There is no wildcard syntax.

## How a grant meets the policies

`halogen::ai::can` checks exposure first, then the grant, then the user's policy. Its result distinguishes a closed operation, a missing scope and a policy denial.

Resource and tenant scopes limit the records a client can reach. The policy checks the requested record too. For example, Shop staff can't delete an order even with `Scope::Delete`.

Users manage their own grants. Managing another user's access requires `revoke_ai_access` on the [user policy](../users-and-access/policies.md#resource-abilities). The default is denial.

## Offer tokens on the account page [#let-users-create-tokens]

The profile generator includes `AiAccess`. On your [profile page](../users-and-access/profile.md), put it after the name and email inputs. The `components` function takes and returns `Form<Profile>`.

::include[../../../rust/examples/shop/src/docs/integrations/access.rs#integrations/access/4]{meta='title="src/admin/pages/profile.rs"'}

The token store supplies the list of personal tokens. Each row shows creation, last use, expiry and **Revoke**. The OAuth store supplies connected clients.

To create a token, enter a name and choose the scopes, resources and expiry. The dialog offers only allowed choices. The lifetime options are 7, 30 or 90 days up to the configured limit. With Shop's 30-day cap the first two qualify. The server rechecks the selection and returns 422 for invalid choices.

Creation requires recent password confirmation. Copy the secret before closing the dialog. The response sets `Cache-Control: no-store` and the account page never returns the secret again. Keep it out of logs, URLs and browser storage.

## Send the bearer credential

Send the credential in the `Authorization` header.

```text
Authorization: Bearer shop_01JF8Z7W2M3K4Q5R6S7T8V9W0X...
```

A token contains a prefix, ULID, random secret and checksum. Halogen parses it from the end, so changing the prefix leaves existing tokens usable. It rejects malformed values before lookup and compares hashes in constant time.

A missing, expired or revoked token gets a 401 challenge.

```text
WWW-Authenticate: Bearer resource_metadata="https://shop.example.com/.well-known/oauth-protected-resource/admin/mcp", scope="read"
```

Insufficient scope returns 403 with `insufficient_scope`. Issue a separate token for a wider grant. OAuth clients ask for additional consent. See [Connect clients](../../shared/connect-clients.md).

## Revoke a token

**Revoke** takes effect on the next request. To let an admin revoke a colleague's token, require access to the member's record and implement `UserPolicy::revoke_ai_access`. This policy checks the acting user's role.

::include[../../../rust/examples/shop/src/docs/integrations/access.rs#integrations/access/7]{meta='title="src/policies/user.rs"'}

The member's record page offers revocation only. Reserve the slugs `access-tokens` and `ai-clients` for these operations. `halogen:prune` removes credentials more than a day after expiry or revocation.

## Follow token and client events

Halogen logs [security events](../reference/events.md#security-events) through tracing before dispatching them to listeners. Token events carry identifiers and grant metadata. A refused grant records the reason without the assertion. Events with an actor can appear in the [activity log](../resources/activity-log.md) without a record.

| Event | Dispatched when | Payload beyond `panel: String` | Level |
|---|---|---|---|
| `AccessTokenCreated` | A user creates a personal token | `actor: Value`, `token: String`, `name: String`, `grant: Grant`, `expires_at: Timestamp` | `info` |
| `AccessTokenRevoked` | A user or administrator revokes a token | `actor: Value`, `user: Value`, `token: String` | `info` |
| `AiClientAuthorized` | Consent or an identity provider grants client access | `actor: Value`, `client: String`, `grant: Grant`, `issuer: Option<String>` | `info` |
| `AiClientRevoked` | A user or administrator revokes client access and its tokens | `actor: Value`, `user: Value`, `client: String` | `info` |
| `AiScopeElevated` | A user grants additional scopes | `actor: Value`, `client: String`, `added: Grant` | `info` |
| `AiGrantRefused` | An identity-provider grant is refused | `issuer: Option<String>`, `client: String`, `reason: String`, `ip: String` | `warn` |

Use the event fake and `assert_security_event` to [check token creation](../testing/mcp.md#create-an-access-token).

## Test token authentication

Use `app.halogen().access_token(&user)` to set scopes, resource limits and expiry in a test. Check an allowed read and a denied write. Change the user's access after creation and repeat the call to verify that the policy still applies.

## See also

- How-to: [Connect clients with OAuth](oauth.md)
- How-to: [Serve an MCP server](mcp-server.md)
- Reference: [Policy methods](../users-and-access/policies.md)
- Explanation: [Security boundaries](../concepts/security.md)
