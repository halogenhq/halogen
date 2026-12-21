---
title: Give clients scoped access
description: Create scoped personal access tokens for AI clients in Go, choose their lifetime and resources, keep each to its panel, and revoke them.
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

Run the installer with the `--ai` flag:

```shell
laravel halogen:install --ai
```

It writes the token store in `admin/access_tokens.go`, the [OAuth server](oauth.md)'s in `admin/oauth.go`, and a migration for each. When the panel's package exists, it prints the setters to add to the panel instead of writing it. Add the `{Name, Run}` line that it prints for each migration to `All` in `database/migrations/migrations.go`, then run `migrate`.

Give the panel the token store beside its [MCP server](mcp-server.md):

::include[../../../go/examples/shop/docs/integrations/access/admin/panel.go#integrations/access/1]{meta='title="admin/panel.go"'}

`Prefix` replaces the default `halogen_` prefix with `shop_`, so a secret scanner tells whose a leaked token is. `MaxLifetime` lowers the longest lifetime from 90 days to 30. Every token expires, even under the default.

`ai.NewAccessTokens` takes the name of its table, which the generated migration creates:

::include[../../../go/examples/shop/database/migrations/ai_access.go#integrations/access/2]{meta='title="database/migrations/create_access_tokens_table.go"'}

A row holds a ULID, its owner, the panel that issued it, a name, the secret's SHA-256 hash and the grant, in `scopes`. The timestamps keep the expiry, the last use and the revocation, and Halogen records a use at most once a minute. Deleting a user deletes their tokens.

An MCP server needs a credential to accept. Without `AccessTokens` or [`OAuth`](oauth.md), the panel's `Register` returns an error, and an [HTTP API](http-api.md) without either fails the same way:

```text
halogen: the admin panel: its MCP server accepts no credential: keep personal access tokens with AccessTokens(ai.NewAccessTokens("halogen_access_tokens")), or let clients ask for access with OAuth(ai.NewOAuthServer("halogen_oauth"))
```

## Choose the scopes

| Scope | Operation |
|---|---|
| `ai.ScopeRead` | Describe, list, read and search |
| `ai.ScopeWrite` | Create and update |
| `ai.ScopeDelete` | Delete |
| `ai.ScopeActions` | Run actions |

`ai.NewGrant` takes the scopes, and `Only` narrows them to the slugs of two resources:

::include[../../../go/examples/shop/docs/integrations/access/admin/ai_access.go#integrations/access/3]{meta='title="admin/ai_access.go"'}

The grant holds `read:orders` and `read:products`. A bare `read` covers every resource, and there is no wildcard.

## Limit a token to some tenants

In a [panel with tenants](../../users-and-access/tenancy.md), a token works in every tenant of its user, and in those that they join later. The account page lets the user pick some of them instead. In code, `ReadOrders().OnlyTenants(&northShop)` returns such a grant, with an error for a tenant model whose key it can't read.

| URL | Answer to a token limited to North Shop |
|---|---|
| North Shop's MCP server or API | As to any other token of the user |
| Another tenant's | `404`, as for a tenant that the user doesn't belong to |
| The panel's own MCP URL, `/admin/mcp` | `403`, as to every credential, since a call runs under a tenant |

The grant names a tenant by its model and its key, so a tenant that takes another's slug gets none of its tokens. A user who leaves a tenant takes their tokens' access to it along. The limit is part of the `ai.Grant` that the token's `scopes` column holds, so a store that keeps the grant keeps the limit.

## How a grant meets the policies

A grant belongs to one user, who chooses it within what the panel offers them. Each call checks what the resource's `AI` opens first, then the grant, then the user's policy. Its answer tells a closed operation, a missing scope and a policy's denial apart.

The resource's and the tenant's scopes bound the records that a client reaches, and the policy checks the requested record too: Shop's staff can't delete an order, even with `ai.ScopeDelete`.

Users manage their own grants. Managing another user's access needs `RevokeAIAccess` in the [policy of the users' resource](../../users-and-access/policies.md#resource-abilities), which denies it when left out.

## Keep each token in its panel [#token-panel]

A token belongs to the panel whose account page created it. That panel's MCP server and HTTP API accept it, under each tenant that its grant reaches. Every other panel refuses it with the `401` of an unknown token, even a panel that keeps its tokens in the same table, for the same user. A grant that one panel's access rule, resources and policies chose never reaches another panel's.

Each panel lists and revokes its own tokens alone, so a user who works in two panels keeps a token for each. Several panels share one table, and one `ai.AccessTokens` value, when they have the same user type. A panel of another user type fails to boot, since a row names its user by the key alone.

The `panel` column holds the panel's path, such as `/admin`, or its domain and its path, such as `admin.example.com/`, when it has a domain of its own. A panel that moves to another path or domain leaves its tokens under the old value. Change their `panel` in the migration that moves it, or let their users create new ones.

A token without a panel, which the [0.5 upgrade](../upgrade/0-5.md#token-panel) leaves on the rows that it doesn't give to one, gets a `401` whose challenge says why:

```text
WWW-Authenticate: Bearer resource_metadata="https://shop.example.com/.well-known/oauth-protected-resource/admin/mcp", scope="read", error="invalid_token", error_description="The token was issued before tokens belonged to a panel, and no panel accepts it: create a new one."
```

`AccessTokens.Authenticate` returns `ai.ErrTokenWithoutPanel` for it, and nil for another panel's token.

## Offer tokens on the account page [#let-users-create-tokens]

The profile generator includes `form.NewAIAccess()`. On your [profile page](../../users-and-access/profile.md), place it after the inputs:

::include[../../../go/examples/shop/admin/profile.go#integrations/access/4]{meta='title="admin/profile.go"'}

The section lists the panel's personal tokens, each row with its creation, last use, expiry and **Revoke**. With an [OAuth server](oauth.md), it lists the connected clients too. The account page offers tokens in a panel with an MCP server, an HTTP API or both.

To create a token, the user enters a name and chooses its scopes, resources, tenants and expiry among the choices open to them: the resources that the panel's MCP server and HTTP API open, and the tenants that the user belongs to. The lifetimes are 7, 30 and 90 days, up to `MaxLifetime`, so this panel offers the first two. The server checks the choice again and answers a wrong one with a `422`.

Creating a token needs a recent [password confirmation](../../users-and-access/profile.md#password-confirmation). The dialog shows the secret once, beside the MCP server's URL in a panel that serves one, and the user copies it before closing the dialog. The response sets `Cache-Control: no-store`, and the account page never shows the secret again. Keep it out of logs, URLs and browser storage.

## Send the bearer credential

A client sends the credential in the `Authorization` header:

```text
Authorization: Bearer shop_01jf8z7w2m3k4q5r6s7t8v9w0x...
```

A token is a prefix, a ULID, 40 random letters and digits, and a CRC32 checksum, which lets a secret scanner check a leaked one offline. Halogen parses it from the end, so a changed prefix leaves the existing tokens working. It refuses a malformed value before any lookup, and compares hashes in constant time.

A missing, expired or revoked token, and another panel's, gets a `401` challenge, which names the metadata of the panel's MCP server:

```text
WWW-Authenticate: Bearer resource_metadata="https://shop.example.com/.well-known/oauth-protected-resource/admin/mcp", scope="read"
```

A scope that the token lacks gets a `403` with `insufficient_scope`, which names the one scope to add. The panel also asks its access rule about the token's user on each request, so a token whose user lost their access to the panel gets a `403`. A wider grant takes another token, and an OAuth client asks for more consent: see [Connect clients](../../shared/connect-clients.md).

## Revoke a token

**Revoke** takes effect on the next request. To let an admin revoke a colleague's token, give the users' resource a View page and its policy a `RevokeAIAccess`, which here checks the acting user's role:

::include[../../../go/examples/shop/docs/integrations/access/policies/users.go#integrations/access/7]{meta='title="policies/users.go"'}

The member's View page lists their tokens of the panel and their clients with **Revoke** alone, under the reserved slugs `access-tokens` and `ai-clients`. Pruning deletes credentials a day after they expire or are revoked, [every hour on the schedule](../deployment/workers.md#schedule-halogenprune).

## Follow token and client events

Halogen logs these [security events](../reference/events.md#security-events) through `log/slog` before it dispatches them. They live in `halogenhq.dev/halogen/ai`, and none holds a secret. A refused grant records its reason without the assertion. The [activity log](../../resources/activity-log.md) keeps none of them, so listen to them where you need a record.

| Event | Dispatched when | Fields beside `Panel` | Level |
|---|---|---|---|
| `AccessTokenCreated` | A user creates a personal token | `Actor`, `Token`, `Name`, `Grant`, `ExpiresAt` | Info |
| `AccessTokenRevoked` | A user or an administrator revokes a token | `Actor`, `User`, `Token` | Info |
| `ClientAuthorized` | A consent or an identity provider grants a client access | `Actor`, `Client`, `Grant`, `Issuer`, empty for a consent | Info |
| `ClientRevoked` | A user or an administrator revokes a client's access and its tokens | `Actor`, `User`, `Client` | Info |
| `ScopeElevated` | A user grants more scopes | `Actor`, `Client`, `Added` | Info |
| `GrantRefused` | An identity provider's grant is refused | `Issuer`, `Client`, `Reason`, `IP` | Warning |

`Grant` and `Added` are `ai.Grant` values, `ExpiresAt` is a `time.Time`, and the rest are strings. `Panel` is the path of the panel where it happened, and `Token` is the token's ID.

## Test token authentication

`halogentest.CreateAccessToken(t, client, "admin", &user, ai.TokenOptions{Grant: ReadOrders()})` creates a token of the panel whose ID it names, without the password confirmation, and returns its plain text, which `client.WithToken` sends. It holds `ai.ScopeRead` over every resource for the longest lifetime unless the options say otherwise, and it dispatches no event. `halogentest.ReadAIAccess` reads what the account page lists.

Check that an accepted token and a revoked one differ, then change the user's access and call again, which the policy still decides. Where two panels share the table, call one panel with the other's token and check its `401`. The account page's own request dispatches `ai.AccessTokenCreated`, whose actor `halogentest.AssertSecurityEvent` checks on the event fake. [Test the MCP server](../testing/mcp.md#create-an-access-token) calls the server with a token.

## See also

- How-to: [Serve an MCP server](mcp-server.md)
- How-to: [Connect clients with OAuth](oauth.md)
- How-to: [Provide a profile and account page](../../users-and-access/profile.md)
- Reference: [Policy methods](../../users-and-access/policies.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
