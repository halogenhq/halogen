---
title: Access Tokens
description: Let users create tokens for their scripts and AI apps, limit what each token may do, and revoke them.
type: how-to
related:
  - ai-and-api/oauth
  - ai-and-api/mcp-server
  - ai-and-api/http-api
  - users/profile
  - reference/events
prerequisites:
  - ai-and-api/index
api:
  rust: halogen::ai::Grant
  go: halogenhq.dev/halogen/ai.Grant
---

## Introduction

An access token lets a script or an AI app work as one of your users, without their password. A user creates it on their profile page, chooses what it may do, and can revoke it at any time. You turn tokens on using the panel's :rust[`access_tokens`]:go[`AccessTokens`] method. In this example, they work on the [MCP server](mcp-server.md):

::include[../../rust/examples/shop/docs/integrations/src/access.rs#integrations/access/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/integrations/access/admin/panel.go#integrations/access/1]{meta='title="admin/panel.go"'}

The same tokens also work on the [HTTP API](http-api.md), if the panel has one. The program sends the token in the `Authorization` header of each request:

```sh
curl -H "Authorization: Bearer $SHOP_TOKEN" https://shop.example.com/admin/api/orders
```

For an AI app that your team connects from its own settings, [OAuth](oauth.md) is easier. The user doesn't have to copy anything. You may offer both.

## Setting up the table

This command writes what you need to store tokens and the clients of [OAuth](oauth.md):

```sh
laravel halogen:install --ai
```

:::rust
It writes the models and their migrations. Run `laravel migrate`, then pass the token model to the panel's `access_tokens` method:
:::

:::go
It writes the migrations. Add the lines it prints to `All` in `database/migrations/migrations.go` and run `laravel migrate`. Then pass the name of the table to `ai.NewAccessTokens`, and the result to the panel's `AccessTokens` method. This is the migration:
:::

::include[../../rust/examples/shop/src/models/access_token.rs#integrations/access/2]{meta='title="src/models/access_token.rs"'}

::include[../../go/examples/shop/database/migrations/ai_access.go#integrations/access/2]{meta='title="database/migrations/create_access_tokens_table.go"'}

:::rust
If your user model isn't `crate::models::User`, name it with `#[access_token(user = ...)]` on the model.
:::

The table never holds the token itself, only a hash of it. The time of the last use is updated at most once a minute.

## Letting users create tokens [#let-users-create-tokens]

Users manage their tokens on their own [profile page](../users/profile.md). Add the section to its form using :rust[`AiAccess::new`]:go[`form.NewAIAccess`]:

::include[../../rust/examples/shop/docs/integrations/src/access.rs#integrations/access/4]{meta='title="src/admin/pages/profile.rs" preview="A profile form with a name and an AI access section, which lists a token of the warehouse script and the connected client Claude, each with a Revoke button, beside a New token button."'}

::include[../../go/examples/shop/docs/integrations/access/admin/profile.go#integrations/access/4]{meta='title="admin/profile.go"'}

**New token** asks for a name, what the token may do, the resources it may reach and when it expires. In a panel with tenants, the user also chooses the tenants. Only what this user may do is offered, and any other choice is refused with a `422`. If they haven't entered their password recently, Halogen asks for it first.

The token is shown once, right after it is created. The user must copy it then, because nobody can read it again.

The section also lists the AI apps the user connected through [OAuth](oauth.md), and shows the address of the MCP server if the panel has one. If the panel has neither tokens nor OAuth, the section stays empty.

## Choosing what a token may do

A token has one or more scopes:

| Scope | In code | Lets the program |
|---|---|---|
| `read` | :rust[`Scope::Read`]:go[`ai.ScopeRead`] | List, read and search records |
| `write` | :rust[`Scope::Write`]:go[`ai.ScopeWrite`] | Create and edit records, and change the links between them |
| `delete` | :rust[`Scope::Delete`]:go[`ai.ScopeDelete`] | Delete records |
| `actions` | :rust[`Scope::Actions`]:go[`ai.ScopeActions`] | Run actions |

A scope covers every resource unless the user limits it to some. A program that asks for more gets a `403`, and the answer names the scope it lacks.

A scope never gives a user more than they already have. If staff may not delete orders, a token with `delete` can't delete them either. Your resources must also [open the operation to AI](resource-access.md) or [to scripts](http-api.md#opening-a-resource).

The profile page offers `write`, `delete` and `actions` when the user may use them:

- A user who may create records in a resource gets each of these scopes that the resource opens.
- For any other user, Halogen asks your policy about the 100 latest records that they can reach. They get `write` if they may update one of them, `delete` if they may delete one, and `actions` if they may run an opened action.

In a panel with tenants, a record of any of the user's tenants counts. A user who may do none of this gets `read`.

### Creating a token in code [#creating-a-token-in-code]

You may also create a token without the profile page, for example in a command that sets up the warehouse script:

::include[../../rust/examples/shop/docs/integrations/src/access.rs#integrations/access/create]{meta='title="src/admin/ai_access.rs"'}

::include[../../go/examples/shop/docs/integrations/access/admin/create.go#integrations/access/create]{meta='title="admin/ai_access.go"'}

:::rust
- `AccessTokens::of` opens the store that your model keeps, and `create` names the panel, the user and the token.
- `grant` sets what the token may do. A token without any scope is refused.
- `expires_in` sets how long it lasts. By default, it lasts as long as the panel allows.
- `plain_text` returns the token to hand over, and `into_token` returns its details, such as its ID.
:::

:::go
- `Create` takes the panel, the ID of the user and the options.
- `Grant` sets what the token may do. A token without any scope is refused.
- `ExpiresIn` sets how long it lasts. By default, it lasts as long as the panel allows.
- `PlainText` returns the token to hand over. Its details, such as its ID, are fields of the same value.
:::

The plain text is only available here, so hand it over at once and never write it to a log.

:::go
The second argument is the panel's path. If the panel has a domain, put it before the path, as in `shop.example.com/admin`.
:::

### Building a grant

What a token may do is called a grant. You build one from scopes with :rust[`Grant::new`]:go[`ai.NewGrant`], and limit it to some resources with :rust[`only`]:go[`Only`]:

::include[../../rust/examples/shop/docs/integrations/src/access.rs#integrations/access/3]{meta='title="src/admin/ai_access.rs"'}

::include[../../go/examples/shop/docs/integrations/access/admin/ai_access.go#integrations/access/3]{meta='title="admin/ai_access.go"'}

If the scopes don't all cover the same resources, list them one by one. This grant may read everything, but write only orders:

::include[../../rust/examples/shop/docs/integrations/src/access.rs#integrations/access/mixed-scopes]{meta='title="src/admin/ai_access.rs"'}

::include[../../go/examples/shop/docs/integrations/access/admin/mixed.go#integrations/access/mixed-scopes]{meta='title="admin/ai_access.go"'}

[OAuth](oauth.md) writes the same grant as `read write:orders`. You may also build it from such a text, with :rust[`"read write:orders".parse::<Grant>()`]:go[`ai.ParseGrant`].

To look at a grant, for example in a listener, use these methods:

| Rust | Go | Tells you |
|---|---|---|
| `allows` | `Allows` | Whether it covers a scope on a resource. |
| `is_within` | `IsWithin` | Whether another grant covers all of it. |
| `needed` | `Needed` | Which scope a program should ask for to do something. |
| `scopes`, `tenants` | `Scopes`, `Tenants` | What it holds, and the tenants it is limited to, if any. |
| `is_empty` | `IsEmpty` | Whether it holds no scope. |
| `ResourceScope::covers` | `ResourceScope.Covers` | Whether one scope covers a resource. |

### Limiting a token to some tenants

In a [panel with tenants](../users/tenancy.md), a token works in every tenant the user belongs to, even those they join later. You may limit it using the :rust[`only_tenants`]:go[`OnlyTenants`] method:

::include[../../rust/examples/shop/docs/integrations/src/access.rs#integrations/access/only-tenants]{meta='title="src/admin/ai_access.rs"'}

::include[../../go/examples/shop/docs/integrations/access/admin/tenants.go#integrations/access/only-tenants]{meta='title="admin/ai_access.go"'}

In any other tenant, the program gets a `404`. The grant remembers the tenant itself, so it doesn't follow an address that another tenant takes over.

:::go
If you only have the IDs of the tenants, use `OnlyTenantIDs`.
:::

### One panel for each token [#token-panel]

A token only works in the panel where it was created, even if two panels share the table. Another panel answers with a `401`, and doesn't list the token on its profile page. The `panel` column holds the panel's path, such as `/admin`, after its domain if it has one.

:::warning
If you move a panel to another path or domain, its tokens stop working. Update the `panel` column at the same time, or ask your users to create other tokens.
:::

## Changing the lifetime and prefix

By default, a token lasts 90 days at most. You may change this limit using the :rust[`max_token_lifetime`]:go[`MaxLifetime`] method. The profile page offers 7, 30 and 90 days, and leaves out those above your limit. If your limit is below 7 days, it offers the limit itself. It suggests 30 days, or the longest it offers. The first example on this page allows 30 days.

Each token starts with `halogen_`. If you choose a prefix of your own with :rust[`token_prefix`]:go[`Prefix`], a tool that looks for leaked secrets can recognize your tokens. The tokens that already exist keep working.

:::rust
Both are methods of `Mcp`, so you set them where you turn on the MCP server. A panel with only an HTTP API uses the defaults.
:::

:::go
Both are methods of the store that `ai.NewAccessTokens` returns.
:::

## Revoking a token

When a user chooses **Revoke** on their profile, the token stops working at the next request. A [queued action](../actions/queued-actions.md) that the token already started still runs, as long as the user has access.

### Letting an admin revoke tokens

An admin may need to do this for someone who left. Add the ability to the policy of your users, which denies it by default:

::include[../../rust/examples/shop/docs/integrations/src/access.rs#integrations/access/7]{meta='title="src/policies/user.rs"'}

::include[../../go/examples/shop/docs/integrations/access/policies/users.go#integrations/access/7]{meta='title="policies/users.go"'}

The View page of a user then shows their tokens and connected apps. An admin can revoke them there, but can't create any.

:::go
The ability belongs to the policy of the resource that lists your users. Until you set it there, nobody sees the tokens of others.
:::

### Revoking tokens in code

To end someone's access when they leave, list their tokens and revoke each one:

::include[../../rust/examples/shop/docs/integrations/src/access.rs#integrations/access/revoke]{meta='title="src/admin/ai_access.rs"'}

::include[../../go/examples/shop/docs/integrations/access/admin/revoke.go#integrations/access/revoke]{meta='title="admin/ai_access.go"'}

:rust[`tokens`]:go[`List`] returns the tokens that weren't revoked, the latest first, including expired ones. :rust[To leave those out, check `is_active`.]:go[To leave those out, check `ExpiresAt`.]

To find out whose token you received, for example in a route of your own, use :rust[`authenticate`]:go[`Authenticate`]. It only accepts a token that works in the panel you name.

### Cleaning up

Old tokens stay in the table until you clean up. The `laravel halogen:prune` command deletes those that expired or were revoked more than a day ago. The store's :rust[`prune`]:go[`Prune`] method does the same for access tokens only.

## Following what happens

Halogen dispatches an event when someone creates or revokes a token, or connects or disconnects an app. You may listen to them to keep a log or to warn your team:

| Event | When |
|---|---|
| `AccessTokenCreated`, `AccessTokenRevoked` | A token is created or revoked. |
| :rust[`AiClientAuthorized`, `AiClientRevoked`]:go[`ClientAuthorized`, `ClientRevoked`] | A user connects or disconnects an app. |
| :rust[`AiScopeElevated`]:go[`ScopeElevated`] | A user gives a connected app more than it had. |
| :rust[`AiGrantRefused`]:go[`GrantRefused`] | Halogen refuses a login from your [identity provider](oauth.md#enterprise). |

None of them holds the token itself.

Creating or revoking a token in your own code dispatches the same events.

See [events](../reference/events.md) for how to listen.

## Available methods

| Option | Rust | Go | Does |
|---|---|---|---|
| Tokens | `Panel::access_tokens` | `Panel.AccessTokens`, `ai.NewAccessTokens` | Accepts access tokens, and sets where they are kept. |
| Lifetime | `Mcp::max_token_lifetime` | `AccessTokens.MaxLifetime` | Limits how long a token lasts, 90 days by default. |
| Prefix | `Mcp::token_prefix` | `AccessTokens.Prefix` | Sets the start of each token, `halogen_` by default. |
| Profile section | `form::AiAccess::new` | `form.NewAIAccess` | Lets users manage their tokens and connected apps. |
| In code | `AccessTokens::of`, `create`, `tokens`, `revoke`, `authenticate`, `prune` | `Create`, `List`, `Revoke`, `Authenticate`, `Prune` | Work with tokens without the profile page. |
| A token to create | `grant`, `expires_in`, `plain_text`, `into_token` | `ai.TokenOptions`, `PlainText` | Sets what the token may do and for how long, and returns it once. |
| Grant | `Grant::new`, `only`, `only_tenants` | `ai.NewGrant`, `Only`, `OnlyTenants`, `OnlyTenantIDs` | Chooses scopes, resources and tenants. |
| Mixed scopes | `Grant::from_iter`, `ResourceScope::every`, `ResourceScope::on`, `parse` | `ai.GrantOf`, `ai.ResourceScope`, `ai.ParseGrant` | Gives each scope resources of its own. |
| Admins | `revoke_ai_access` in the policy | `RevokeAIAccess` in `Policy` | Lets some users revoke the tokens of others. |
