---
title: Give clients scoped access
description: Create scoped personal access tokens for AI clients, choose their lifetime and resources, keep each to its panel, and revoke them from the account page.
type: how-to
related:
  - integrations/oauth
  - integrations/mcp-server
  - users-and-access/profile
  - testing/mcp
prerequisites:
  - integrations
---

Give a client a personal access token that reads orders and products. Its owner keeps control of the grant and revokes it from their account, and only the panel that issued it accepts it. [APIs and AI](index.md) explains how a resource, a token and the user's policy each limit a request.

## Register the token store

Run `laravel halogen:install --ai` and migrate. It writes the `AccessToken` model and its migration, beside the models of the [OAuth server](oauth.md). Give the panel the token store beside its [MCP server](mcp-server.md), with `laravel::time::ToSpan` in scope for `30.days()`:

::include[../../../rust/examples/shop/docs/integrations/src/access.rs#integrations/access/1]{meta='title="src/admin/mod.rs"'}

`Mcp::token_prefix` replaces the default `halogen_` prefix with `shop_`, so a secret scanner tells whose a leaked token is. `Mcp::max_token_lifetime` lowers the longest lifetime from 90 days to 30. Every token expires, even under the default.

The `AccessToken` model maps to `halogen_access_tokens`, and derives `halogen::AccessTokenStore` after its `#[model(..)]`. The derive implements `halogen::store::AccessTokenStore`, whose queries each keep to one user's tokens by the user's key, and to one panel's. It takes `#[access_token(user = ..)]` only when the panel's user isn't `crate::models::User`.

::include[../../../rust/examples/shop/src/models/access_token.rs#integrations/access/2]{meta='title="src/models/access_token.rs"'}

A row holds a ULID, its owner, the panel that issued it, a name, the secret's SHA-256 hash and a `Json<Grant>`, and `#[serde(skip)]` keeps `token_hash` out of the model's JSON. The timestamps keep the expiry, the last use and the revocation, and Halogen records a use at most once a minute. Deleting a user deletes their tokens.

An MCP server needs a credential to accept. Without `access_tokens` or [`oauth`](oauth.md), the boot refuses the panel with ``its MCP server accepts no credential: keep personal access tokens with `.access_tokens::<S>()`, or let clients ask for access with `.oauth::<S>()` ``. An [HTTP API](http-api.md) without either fails the same way.

## Choose the scopes

| Scope | Operation |
|---|---|
| `Scope::Read` | Describe, list, read and search |
| `Scope::Write` | Create and update |
| `Scope::Delete` | Delete |
| `Scope::Actions` | Run actions |

`Grant::new` takes the scopes, and `only` narrows them to the slugs of two resources:

::include[../../../rust/examples/shop/docs/integrations/src/access.rs#integrations/access/3]{meta='title="src/admin/ai_access.rs"'}

The grant holds `read:orders` and `read:products`. A bare `read` covers every resource, and there is no wildcard.

## Limit a token to some tenants

In a [panel with tenants](../../users-and-access/tenancy.md), a token works in every tenant of its user, and in those that they join later. The account page lets the user pick some of them instead. In code, `read_orders().only_tenants([&north_shop])?` returns such a grant, and fails for a tenant that serializes without its key.

| URL | Answer to a token limited to North Shop |
|---|---|
| North Shop's MCP server or API | As to any other token of the user |
| Another tenant's | `404`, as for a tenant that the user doesn't belong to |
| The panel's own MCP URL, `/admin/mcp` | `403`, as to every credential, since a call runs under a tenant |

The grant names a tenant by its model and its key, so a tenant that takes another's slug gets none of its tokens. A user who leaves a tenant takes their tokens' access to it along. The limit is part of the `Grant` that the token's `scopes` column holds, so a store that keeps the grant keeps the limit.

## How a grant meets the policies

A grant belongs to one user, who chooses it within what the panel offers them. Each call checks what the resource's `fn ai` opens first, then the grant, then the user's policy. Its answer tells a closed operation, a missing scope and a policy's denial apart.

The resource's and the tenant's scopes bound the records that a client reaches, and the policy checks the requested record too: Shop's staff can't delete an order, even with `Scope::Delete`.

Users manage their own grants. Managing another user's access needs `revoke_ai_access` on the [user policy](../../users-and-access/policies.md#resource-abilities), which denies it by default.

## Keep each token in its panel [#token-panel]

A token belongs to the panel whose account page created it. That panel's MCP server and HTTP API accept it, under each tenant that its grant reaches. Every other panel refuses it with the `401` of an unknown token, even a panel that keeps its tokens in the same table, for the same user. A grant that one panel's access rule, resources and policies chose never reaches another panel's.

Each panel lists and revokes its own tokens alone, so a user who works in two panels keeps a token for each. Several panels share one table when they have the same user type.

The `panel` column holds the panel's path, such as `/admin`, or its domain and its path, such as `admin.example.com/`, when it has a domain of its own. A panel that moves to another path or domain leaves its tokens under the old value. Change their `panel` in the migration that moves it, or let their users create new ones.

A token without a panel, which the [0.5 upgrade](../upgrade/0-5.md#token-panel) leaves on the rows that it doesn't give to one, gets a `401` whose challenge says why:

```text
WWW-Authenticate: Bearer resource_metadata="https://shop.example.com/.well-known/oauth-protected-resource/admin/mcp", scope="read", error="invalid_token", error_description="The token was issued before tokens belonged to a panel, and no panel accepts it: create a new one."
```

## Offer tokens on the account page [#let-users-create-tokens]

The profile generator includes `AiAccess`. On your [profile page](../../users-and-access/profile.md), put it after the name and email inputs, in the `components` function that takes and returns `Form<Profile>`:

::include[../../../rust/examples/shop/docs/integrations/src/access.rs#integrations/access/4]{meta='title="src/admin/pages/profile.rs"'}

The section lists the panel's personal tokens, each row with its creation, last use, expiry and **Revoke**. With an [OAuth server](oauth.md), it lists the connected clients too. The account page offers tokens in a panel with an MCP server, an [HTTP API](http-api.md) or both.

To create a token, the user enters a name and chooses its scopes, resources, tenants and expiry among the choices open to them: the resources that the panel's MCP server and HTTP API open, and the tenants that the user belongs to. The lifetimes are 7, 30 and 90 days, up to `max_token_lifetime`, so Shop offers the first two. The server checks the choice again and answers a wrong one with a `422`.

Creating a token needs a recent [password confirmation](../../users-and-access/profile.md#password-confirmation). The dialog shows the secret once, beside the MCP server's URL in a panel that serves one, and the user copies it before closing the dialog. The response sets `Cache-Control: no-store`, and the account page never shows the secret again. Keep it out of logs, URLs and browser storage.

## Send the bearer credential

A client sends the credential in the `Authorization` header:

```text
Authorization: Bearer shop_01jf8z7w2m3k4q5r6s7t8v9w0x...
```

A token is a prefix, a ULID, a random secret and a checksum. Halogen parses it from the end, so a changed prefix leaves the existing tokens working. It refuses a malformed value before any lookup, and compares hashes in constant time.

A missing, expired or revoked token, and another panel's, gets a `401` challenge, which names the metadata of the panel's MCP server:

```text
WWW-Authenticate: Bearer resource_metadata="https://shop.example.com/.well-known/oauth-protected-resource/admin/mcp", scope="read"
```

A scope that the token lacks gets a `403` with `insufficient_scope`, which names the one scope to add. The panel also asks its access rule about the token's user on each request, so a token whose user lost their access to the panel gets a `403`. A wider grant takes another token, and an OAuth client asks for more consent: see [Connect clients](../../shared/connect-clients.md).

## Revoke a token

**Revoke** takes effect on the next request. To let an admin revoke a colleague's token, give the users' resource a View page and its policy `revoke_ai_access`, which here checks the acting user's role:

::include[../../../rust/examples/shop/docs/integrations/src/access.rs#integrations/access/7]{meta='title="src/policies/user.rs"'}

The member's View page lists their tokens of the panel and their clients with **Revoke** alone, under the reserved slugs `access-tokens` and `ai-clients`. `halogen:prune` deletes credentials a day after they expire or are revoked.

## Follow token and client events

Halogen logs these [security events](../reference/events.md#security-events) through `tracing` before it dispatches them. They carry identifiers and the grant's metadata, and none holds a secret. A refused grant records its reason without the assertion. The [activity log](../../resources/activity-log.md) keeps none of them, so listen to them where you need a record.

| Event | Dispatched when | Payload beyond `panel: String` | Level |
|---|---|---|---|
| `AccessTokenCreated` | A user creates a personal token | `actor: Value`, `token: String`, `name: String`, `grant: Grant`, `expires_at: Timestamp` | `info` |
| `AccessTokenRevoked` | A user or an administrator revokes a token | `actor: Value`, `user: Value`, `token: String` | `info` |
| `AiClientAuthorized` | A consent or an identity provider grants a client access | `actor: Value`, `client: String`, `grant: Grant`, `issuer: Option<String>` | `info` |
| `AiClientRevoked` | A user or an administrator revokes a client's access and its tokens | `actor: Value`, `user: Value`, `client: String` | `info` |
| `AiScopeElevated` | A user grants more scopes | `actor: Value`, `client: String`, `added: Grant` | `info` |
| `AiGrantRefused` | An identity provider's grant is refused | `issuer: Option<String>`, `client: String`, `reason: String`, `ip: String` | `warn` |

`panel` is the path of the panel where it happened, and `token` is the token's ID.

## Test token authentication

`app.halogen().access_token(&user)` creates a token of the panel without the password confirmation, with `scopes`, `only::<R>()`, `only_tenants` and `expires_in` to shape it. `app.halogen().panel::<P>()` names another panel by its ID type before `access_token`. The token holds `Scope::Read` over every resource for the longest lifetime unless set. `create` returns its plain text and dispatches `AccessTokenCreated`, which the event fake and `assert_security_event` [check](../testing/mcp.md#create-an-access-token).

Check an allowed read and a refused write, then change the user's access and call again, which the policy still decides. Where two panels share the table, call one panel with the other's token and check its `401`.

## See also

- How-to: [Connect clients with OAuth](oauth.md)
- How-to: [Serve an MCP server](mcp-server.md)
- How-to: [Upgrade to 0.5](../upgrade/0-5.md#token-panel)
- Reference: [Policy methods](../../users-and-access/policies.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
