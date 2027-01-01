---
title: Access Tokens
description: Let users create tokens for their scripts and AI apps, limit what each token may do, and revoke them.
---

## Introduction

An access token lets a script or an AI app work as one of your users, without their password. The user creates it on their profile page, chooses what it may do and may revoke it at any time. To accept tokens, call the panel's :rust[`access_tokens`]:go[`AccessTokens`]:php[`accessTokens`] method. Here, they work on the [MCP server](mcp-server.md):

::include[../../rust/examples/shop/docs/integrations/src/access.rs#integrations/access/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/integrations/access/admin/access_tokens.go#integrations/access/1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Snippets.php#integrations/access/1]{meta='title="app/Providers/AdminPanelProvider.php"'}

If the panel has an [HTTP API](http-api.md), the same tokens work there. A program sends its token in the `Authorization` header of each request:

```sh
curl -H "Authorization: Bearer $SHOP_TOKEN" https://shop.example.com/admin/api/orders
```

For an AI app that your team connects from the app's own settings, [OAuth](oauth.md) is easier, because the user has nothing to copy. You may offer both.

## Setting up the table

:rust[This command writes the tables for]:go[This command writes the tables for]:php[Halogen keeps its tokens with Laravel Sanctum. These commands install it and create the tables for] tokens and for the apps that connect through [OAuth](oauth.md):

:::rust
```sh
laravel halogen:install --ai
```
:::

:::go
```sh
laravel halogen:install --ai
```
:::

:::php
```sh
composer require laravel/sanctum
php artisan vendor:publish --tag=halogen-ai-migrations
php artisan migrate
```
:::

:::rust
You get the models and their migrations. Run `laravel migrate`, then pass the token model to the panel's `access_tokens` method:
:::

:::go
You get the migrations. Run `laravel migrate`, then pass the name of the table to `ai.NewAccessTokens`, and the result to the panel's `AccessTokens` method. This is the migration:
:::

::include[../../rust/examples/shop/src/models/access_token.rs#integrations/access/2]{meta='title="src/models/access_token.rs"'}

::include[../../go/examples/shop/database/migrations/ai_access.go#integrations/access/2]{meta='title="database/migrations/create_access_tokens_table.go"'}

:::rust
If your user model isn't `crate::models::User`, name it with `#[access_token(user = ...)]` on the token model.
:::

The table holds a hash of each token, never the token itself. The time of the last use is saved at most once a minute.

## Letting users create tokens [#let-users-create-tokens]

Users manage their tokens on their [profile page](../users/profile.md). To add this section to its form, use :rust[`AiAccess::new`]:go[`form.NewAIAccess`]:php[`AiAccess::make`]:

::include[../../rust/examples/shop/docs/integrations/src/access.rs#integrations/access/4]{meta='title="src/admin/pages/profile.rs" preview="A profile form with a name and an AI access section, which lists a token of the warehouse script and the connected client Claude, each with a Revoke button, beside a New token button."'}

::include[../../go/examples/shop/docs/integrations/access/admin/profile.go#integrations/access/4]{meta='title="admin/profile.go"'}

::include[../../php/examples/shop/docs/app/Integrations/ProfilePage.php#integrations/access/4]{meta='title="app/Admin/Pages/ProfilePage.php"'}

**New token** asks for a name, what the token may do, the resources it may reach and when it expires. In a panel with tenants, the user also chooses the tenants. The form offers only what this user may do, and any other choice is refused with a `422`. If the user hasn't entered their password recently, Halogen asks for it first.

The token appears once, right after it is created. The user must copy it then, because nobody can read it again.

The section also lists the AI apps the user connected through [OAuth](oauth.md). If the panel has an MCP server, it shows the server's address. The section is empty in a panel that has neither tokens nor OAuth.

## Choosing what a token may do

A token has one or more scopes:

| Scope | In code | Lets the program |
|---|---|---|
| `read` | :rust[`Scope::Read`]:go[`ai.ScopeRead`]:php[`AiScope::Read`] | List, read and search records |
| `write` | :rust[`Scope::Write`]:go[`ai.ScopeWrite`]:php[`AiScope::Write`] | Create and edit records, and change the links between them |
| `delete` | :rust[`Scope::Delete`]:go[`ai.ScopeDelete`]:php[`AiScope::Delete`] | Delete records |
| `actions` | :rust[`Scope::Actions`]:go[`ai.ScopeActions`]:php[`AiScope::Actions`] | Run actions |

A scope covers every resource unless the user limits it to some. If a program asks for more, it gets a `403` that names the missing scope.

A scope never gives a user more than they already have. If staff may not delete orders, a token with `delete` can't delete them either. Your resource must also open the operation [to AI](resource-access.md) or [to scripts](http-api.md#opening-a-resource).

The profile page offers `write`, `delete` and `actions` to the users who can make use of them:

- A user who may create records in a resource is offered each of these scopes that the resource opens.
- For any other user, Halogen asks your policy about the 100 latest records they can reach. It offers `write` if they may update one of them, `delete` if they may delete one, and `actions` if they may run an opened action.

In a panel with tenants, a record of any of the user's tenants counts. A user who may do none of this is offered `read`.

### Creating a token in code [#creating-a-token-in-code]

You may also create a token without the profile page, for example in a command that sets up the warehouse script:

::include[../../rust/examples/shop/docs/integrations/src/access.rs#integrations/access/create]{meta='title="src/admin/ai_access.rs"'}

::include[../../go/examples/shop/docs/integrations/access/admin/create.go#integrations/access/create]{meta='title="admin/ai_access.go"'}

::include[../../php/examples/shop/docs/app/Integrations/CreateWarehouseToken.php#integrations/access/create]{meta='title="app/Console/Commands/CreateWarehouseToken.php"'}

:::rust
- `AccessTokens::of` opens the store of your token model. Its `create` method takes the panel, the user and the token.
- `grant` sets what the token may do. A token without a scope is refused.
- `expires_in` sets how long it lasts. By default, it lasts as long as the panel allows.
- `plain_text` returns the token to hand over, and `into_token` returns its details, such as its ID.
:::

:::php
- `create` takes the panel's ID, the user, a name, the grant and the time when the token expires.
- The grant sets what the token may do.
- If you pass no time, the token lasts for 30 days, or for your limit if that is shorter.
- `plainText` is the token to hand over. Its details, such as its ID, are in `token`.
:::

:::go
- `Create` takes the panel, the ID of the user and the options.
- `Grant` sets what the token may do. A token without a scope is refused.
- `ExpiresIn` sets how long it lasts. By default, it lasts as long as the panel allows.
- `PlainText` returns the token to hand over. Its details, such as its ID, are fields of the same value.
:::

You can read the plain text only here. Hand it over at once and never write it to a log.

:::go
The second argument is the panel's path. If the panel has a domain, put it before the path, as in `shop.example.com/admin`.
:::

### Building a grant

A grant says what a token may do. You build one from scopes with :rust[`Grant::new`]:go[`ai.NewGrant`]:php[`Grant::make`], and limit it to some resources with :rust[`only`]:go[`Only`]:php[`only`]:

::include[../../rust/examples/shop/docs/integrations/src/access.rs#integrations/access/3]{meta='title="src/admin/ai_access.rs"'}

::include[../../go/examples/shop/docs/integrations/access/admin/ai_access.go#integrations/access/3]{meta='title="admin/ai_access.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Snippets.php#integrations/access/3]{meta='title="app/Ai/Grants.php"'}

If the scopes don't all cover the same resources, :rust[list them one by one]:go[list them one by one]:php[build a grant for each and join them with the `with` method]. This grant may read everything, but write only orders:

::include[../../rust/examples/shop/docs/integrations/src/access.rs#integrations/access/mixed-scopes]{meta='title="src/admin/ai_access.rs"'}

::include[../../go/examples/shop/docs/integrations/access/admin/mixed.go#integrations/access/mixed-scopes]{meta='title="admin/ai_access.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Snippets.php#integrations/access/mixed-scopes]{meta='title="app/Ai/Grants.php"'}

In [OAuth](oauth.md), the same grant is written as `read write:orders`.:rust[ You may also build it from such a text, with `"read write:orders".parse::<Grant>()`.]:go[ You may also build it from such a text, with `ai.ParseGrant`.]

:::rust
To look at a grant, for example in a listener, use these methods:

| Method | Tells you |
|---|---|
| `allows` | Whether it covers a scope on a resource. |
| `is_within` | Whether another grant covers all of it. |
| `needed` | Which scope a program should ask for to do something. |
| `scopes`, `tenants` | What it holds, and the tenants it is limited to, if any. |
| `is_empty` | Whether it holds no scope. |
| `ResourceScope::covers` | Whether one scope covers a resource. |
:::

:::go
To look at a grant, for example in a listener, use these methods:

| Method | Tells you |
|---|---|
| `Allows` | Whether it covers a scope on a resource. |
| `IsWithin` | Whether another grant covers all of it. |
| `Needed` | Which scope a program should ask for to do something. |
| `Scopes`, `Tenants` | What it holds, and the tenants it is limited to, if any. |
| `IsEmpty` | Whether it holds no scope. |
| `ResourceScope.Covers` | Whether one scope covers a resource. |
:::

:::php
A listener gets the same grant as text. The `abilities` of its [event](#following-what-happens) hold the scopes, such as `read` or `write:orders`, and `tenants` holds the keys of the tenants.
:::

### Limiting a token to some tenants

In a [panel with tenants](../users/tenancy.md), a token works in every tenant the user belongs to, even those they join later. To limit it, use the :rust[`only_tenants`]:go[`OnlyTenants`]:php[`onlyTenants`] method:

::include[../../rust/examples/shop/docs/integrations/src/access.rs#integrations/access/only-tenants]{meta='title="src/admin/ai_access.rs"'}

::include[../../go/examples/shop/docs/integrations/access/admin/tenants.go#integrations/access/only-tenants]{meta='title="admin/ai_access.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Snippets.php#integrations/access/only-tenants]{meta='title="app/Ai/Grants.php"'}

In any other tenant, the program gets a `404`. The grant remembers the tenant and not its address. If another tenant takes over the address, the token doesn't work there.

:::go
If you only have the IDs of the tenants, use `OnlyTenantIDs`. It takes them as a grant's `Tenants` method returns them.
:::

### One panel for each token [#token-panel]

A token works only in the panel where it was created, even if two panels share the table. Another panel answers with a `401`, and doesn't list the token on its profile page. The `panel` column holds :rust[the panel's path, such as `/admin`, after its domain if it has one]:go[the panel's path, such as `/admin`, after its domain if it has one]:php[the panel's ID, such as `admin`].

:::warning
If you :rust[move a panel to another path or domain]:go[move a panel to another path or domain]:php[change the ID of a panel], its tokens stop working. Update the `panel` column at the same time, or ask your users to create other tokens.
:::

:::rust
A token from before 0.5 has no panel, and every panel refuses it. Fill in the panel that created it, only for the tokens that you are sure about:

```sql
UPDATE halogen_access_tokens SET panel = '/admin' WHERE id IN ('01jf8z7w2m3k4q5r6s7t8v9w0x', '01jf8z7w2m3k4q5r6s7t8v9w0y');
```

Revoke the others, and ask their owners to create new ones.
:::

:::go
A token from before 0.5 has no panel, and every panel refuses it. Fill in the panel that created it, only for the tokens that you are sure about:

```sql
UPDATE halogen_access_tokens SET panel = '/admin' WHERE id IN ('01jf8z7w2m3k4q5r6s7t8v9w0x', '01jf8z7w2m3k4q5r6s7t8v9w0y');
```

Revoke the others, and ask their owners to create new ones.
:::

## Changing the lifetime and prefix

By default, a token lasts 90 days at most. To change this limit, use the :rust[`max_token_lifetime`]:go[`MaxLifetime`]:php[`maxTokenLifetime`] method. The first example on this page allows 30 days.

The profile page offers 7, 30 and 90 days, and leaves out those above your limit. If your limit is below 7 days, it offers the limit itself. It suggests 30 days, or the longest time it offers.

Each token starts with `halogen_`:rust[. With `token_prefix`, you may choose a prefix of your own, which a tool that looks for leaked secrets can recognize. The tokens that already exist keep working.]:go[. With `Prefix`, you may choose a prefix of your own, which a tool that looks for leaked secrets can recognize. The tokens that already exist keep working.]:php[ and ends with a checksum, so a tool that looks for leaked secrets can recognize it.]

:::rust
Both are methods of `Mcp`, so you set them where you turn on the MCP server. A panel with only an HTTP API uses the defaults.
:::

:::go
Both are methods of the store that `ai.NewAccessTokens` returns.
:::

## Revoking a token

When a user chooses **Revoke** on their profile, the token stops working at the next request. A [queued action](../actions/queued-actions.md) that it already started still runs, as long as the user has access.

A [password reset](../users/password-reset.md#access-tokens-and-connected-apps) ends all of a user's tokens. If the user changes their password on the profile page, the tokens keep working.

### Letting an admin revoke tokens

When someone leaves, an admin may need to revoke their tokens. Nobody may do this until you add the ability to the policy of your users:

::include[../../rust/examples/shop/docs/integrations/src/access.rs#integrations/access/7]{meta='title="src/policies/user.rs"'}

::include[../../go/examples/shop/docs/integrations/access/policies/users.go#integrations/access/7]{meta='title="policies/users.go"'}

::include[../../php/examples/shop/docs/app/Integrations/UserPolicy.php#integrations/access/7]{meta='title="app/Policies/UserPolicy.php"'}

The View page of a user then shows their tokens and connected apps. An admin can revoke them there, but can't create any.

:::go
The ability belongs to the policy of the resource that lists your users. Until you set it there, nobody sees the tokens of others.
:::

### Revoking tokens in code

To end someone's access in code, list their tokens and revoke each one:

::include[../../rust/examples/shop/docs/integrations/src/access.rs#integrations/access/revoke]{meta='title="src/admin/ai_access.rs"'}

::include[../../go/examples/shop/docs/integrations/access/admin/revoke.go#integrations/access/revoke]{meta='title="admin/ai_access.go"'}

::include[../../php/examples/shop/docs/app/Integrations/Snippets.php#integrations/access/revoke]{meta='title="app/Ai/RevokeTokens.php"'}

:rust[`tokens`]:go[`List`]:php[The query of `of`] returns the tokens that weren't revoked, the latest first. Expired ones are included. :rust[To leave those out, check `is_active`.]:go[To leave those out, check `ExpiresAt`.]:php[To leave those out, add a condition on `expires_at`.]

:::rust
To find out whose token you received, for example in a route of your own, use `authenticate`. It accepts only a token that works in the panel you name.
:::

:::go
To find out whose token you received, for example in a route of your own, use `Authenticate`. It accepts only a token that works in the panel you name.
:::

### Cleaning up

Old tokens stay in the table until you clean up. The :rust[`laravel halogen:prune`]:go[`laravel halogen:prune`]:php[`php artisan halogen:prune`] command deletes those that expired:rust[ or were revoked]:go[ or were revoked] more than a day ago. :rust[The store's `prune` method does the same for access tokens only.]:go[The store's `Prune` method does the same for access tokens only.]:php[A token that you revoke is deleted at once.]

## Following what happens

Halogen dispatches an event when someone creates or revokes a token, or connects or disconnects an app, and when an app calls a tool. Listen to these [events](../reference/events.md) to keep a log or to warn your team:

| Event | When |
|---|---|
| `AccessTokenCreated`, `AccessTokenRevoked` | A token is created or revoked, or a password reset ends it. |
| :rust[`AiClientAuthorized`, `AiClientRevoked`]:go[`ClientAuthorized`, `ClientRevoked`]:php[`AiClientAuthorized`, `AiClientRevoked`] | A user connects or disconnects an app, or a password reset disconnects it. |
| :rust[`AiScopeElevated`]:go[`ScopeElevated`]:php[`AiScopeElevated`] | A user gives a connected app more than it had. |
| :rust[`AiGrantRefused`]:go[`GrantRefused`]:php[`AiGrantRefused`] | Halogen refuses a login from your [identity provider](oauth.md#enterprise). |
| :rust[`AiToolCalled`]:go[`halogen.AIToolCalled`]:php[`AiToolCalled`] | An app [calls a tool](mcp-server.md#following-what-apps-do), such as the one that lists records. |

No event holds the token itself. Creating or revoking a token in your own code dispatches the same events.

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Tokens | `Panel::access_tokens` | `Panel.AccessTokens`, `ai.NewAccessTokens` | `Panel::accessTokens` | Accepts access tokens, and sets where they are kept. |
| Lifetime | `Mcp::max_token_lifetime` | `AccessTokens.MaxLifetime` | `Panel::maxTokenLifetime` | Limits how long a token lasts, 90 days by default. |
| Prefix | `Mcp::token_prefix` | `AccessTokens.Prefix` |  | Sets the start of each token, `halogen_` by default. |
| Profile section | `form::AiAccess::new` | `form.NewAIAccess` | `Form\AiAccess::make` | Lets users manage their tokens and connected apps. |
| In code | `AccessTokens::of`, `create`, `tokens`, `revoke`, `authenticate`, `prune` | `Create`, `List`, `Revoke`, `Authenticate`, `Prune` | `AccessTokens::create`, `of`, `revoke` | Work with tokens without the profile page. |
| A token to create | `grant`, `expires_in`, `plain_text`, `into_token` | `ai.TokenOptions`, `PlainText` | The arguments of `create`, `plainText`, `token` | Sets what the token may do and for how long, and returns it once. |
| Grant | `Grant::new`, `only`, `only_tenants` | `ai.NewGrant`, `Only`, `OnlyTenants`, `OnlyTenantIDs` | `Grant::make`, `only`, `onlyTenants` | Chooses scopes, resources and tenants. |
| Mixed scopes | `Grant::from_iter`, `ResourceScope::every`, `ResourceScope::on`, `parse` | `ai.GrantOf`, `ai.ResourceScope`, `ai.ParseGrant` | `with` | Gives each scope resources of its own. |
| Admins | `revoke_ai_access` in the policy | `RevokeAIAccess` in `Policy` | `revokeAiAccess` in the policy | Lets some users revoke the tokens of others. |
