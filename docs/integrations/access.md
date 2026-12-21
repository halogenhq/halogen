---
title: Access tokens
description: Issue personal access tokens for the MCP server and HTTP API, limit their scope and revoke them on the account page.
type: how-to
related:
  - integrations/oauth
  - users-and-access/profile
  - test-and-deploy/test-extensions
  - reference/events
prerequisites:
  - integrations
api:
  rust: halogen::ai::Grant
  go: halogenhq.dev/halogen/ai.Grant
---

Give a script or MCP client a personal access token for the records its user wants it to reach.

::include[../../rust/examples/shop/docs/integrations/src/access.rs#integrations/access/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/integrations/access/admin/panel.go#integrations/access/1]{meta='title="admin/panel.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Token store | `Panel::access_tokens` | `Panel.AccessTokens` | Registers the table of personal tokens. |
| Prefix | `Mcp::token_prefix` | `AccessTokens.Prefix` | Replaces `halogen_` for future tokens. Existing tokens still work. |
| Maximum lifetime | `Mcp::max_token_lifetime` | `AccessTokens.MaxLifetime` | Caps expiry at 90 days by default. |
| Grant | `Grant::new` | `ai.NewGrant` | Selects scopes across resources. |
| Resource limit | `only` | `Only` | Restricts those scopes to resource slugs. |
| Tenant limit | `only_tenants` | `OnlyTenants` | Restricts the grant to the supplied tenants. |
| Account controls | `AiAccess::new` | `form.NewAIAccess` | Lists personal tokens and connected OAuth clients. |
| Administrative revocation | `revoke_ai_access` | `RevokeAIAccess` | Lets an authorized user revoke a colleague's access. |

## Register the token store

Run `laravel halogen:install --ai`. :go[Add the printed migration entries to `All` in `database/migrations/migrations.go`.] Apply the migrations. Register the store with the [MCP server](mcp-server.md), the [HTTP API](http-api.md) or both. Either server needs personal tokens or [OAuth](oauth.md) to pass the boot check.

:::rust
The generated `AccessToken` derives `halogen::AccessTokenStore` after `#[model]`. If your user type differs from `crate::models::User`, set the `user` argument of `#[access_token]`.
:::

:::go
Pass the table name from the migration to `ai.NewAccessTokens`.
:::

::include[../../rust/examples/shop/src/models/access_token.rs#integrations/access/2]{meta='title="src/models/access_token.rs"'}

::include[../../go/examples/shop/database/migrations/ai_access.go#integrations/access/2]{meta='title="database/migrations/create_access_tokens_table.go"'}

The table holds the token's hash, owner, grant, expiry and revocation time. The server updates its last use at most once a minute.

## Choose the scopes

| Grant | Rust | Go | Allows |
|---|---|---|---|
| `read` | `Scope::Read` | `ai.ScopeRead` | Discover, list, read and search |
| `write` | `Scope::Write` | `ai.ScopeWrite` | Create, update and change relationship links |
| `delete` | `Scope::Delete` | `ai.ScopeDelete` | Delete a record |
| `actions` | `Scope::Actions` | `ai.ScopeActions` | Run actions |

Use `read:orders` to name one resource. A bare `read` applies to all resources. To combine orders and products, build a grant from both slugs.

::include[../../rust/examples/shop/docs/integrations/src/access.rs#integrations/access/3]{meta='title="src/admin/ai_access.rs"'}

::include[../../go/examples/shop/docs/integrations/access/admin/ai_access.go#integrations/access/3]{meta='title="admin/ai_access.go"'}

### Limit a token to some tenants

A grant covers every tenant the user belongs to, including any they join later. To limit it to North Shop, use :rust[`read_orders().only_tenants([&north_shop])?`]:go[`ReadOrders().OnlyTenants(&northShop)`]. The grant stores tenant identities, so reusing a URL slug doesn't transfer access. An excluded tenant returns `404`.

### Keep tokens in their issuing panel [#token-panel]

Only the issuing panel accepts, lists and revokes a token, even when panels share a table. The `panel` column holds the path, such as `/admin`, prefixed by the domain when configured. Migrate that value if you move the panel, or issue replacement tokens.

## Let users create tokens

Place the access controls on the [profile page](../users-and-access/profile.md).

::include[../../rust/examples/shop/docs/integrations/src/access.rs#integrations/access/4]{meta='title="src/admin/pages/profile.rs"'}

::include[../../go/examples/shop/admin/profile.go#integrations/access/4]{meta='title="admin/profile.go"'}

In **AI access**, choose a name, scopes, resources, tenants and expiry. The account page offers 7, 30 and 90 days up to the configured maximum. Creation requires recent password confirmation. Copy the secret to the client's credential store before closing the dialog. It appears once.

The dialog also shows the MCP URL when the panel serves one. A choice outside the offered scopes or lifetimes returns `422`.

### How a grant meets the policies

Send the token in the `Authorization` header with the `Bearer` scheme. An expired, revoked or wrong-panel token returns `401`. A `403` challenge with `insufficient_scope` names the missing scope. Issue another token if necessary. The user's policies still apply, so a delete grant won't let Shop's staff delete orders.

## Revoke a token

Choose **Revoke** to stop access on the next request. To offer this control on another user's View page, add the ability to the users' policy. It denies access by default.

::include[../../rust/examples/shop/docs/integrations/src/access.rs#integrations/access/7]{meta='title="src/policies/user.rs"'}

::include[../../go/examples/shop/docs/integrations/access/policies/users.go#integrations/access/7]{meta='title="policies/users.go"'}

The member's View page offers revocation only. Run `laravel halogen:prune` to remove tokens that expired or were revoked more than a day ago.

## Follow token and client events

Listen for [security events](../rust/reference/events.md#security-events) to audit access. Personal tokens emit `AccessTokenCreated` and `AccessTokenRevoked`. OAuth emits :rust[`AiClientAuthorized`, `AiClientRevoked`, `AiScopeElevated` and `AiGrantRefused`]:go[`ClientAuthorized`, `ClientRevoked`, `ScopeElevated` and `GrantRefused`]. The events omit secrets. To check who created a token, exercise the account page and [assert the event](../test-and-deploy/test-actions.md#events-and-notifications).
