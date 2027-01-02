# Access Tokens

Let users create tokens for their scripts and AI apps, limit what each token may do, and revoke them.

## Introduction

An access token lets a script or an AI app work as one of your users, without their password. The user creates it on their profile page, chooses what it may do and may revoke it at any time. To accept tokens, call the panel's `access_tokens` method. Here, they work on the [MCP server](mcp-server.md):

```rs title="src/admin/mod.rs"
use halogen::Panel;
use halogen::ai::Mcp;
use laravel::time::ToSpan;

use crate::models::{AccessToken, User};

pub fn panel(panel: Panel<User>) -> Panel<User> {
    panel.access_tokens::<AccessToken>().mcp(
        Mcp::new()
            .token_prefix("shop_")
            .max_token_lifetime(30.days()),
    )
}
```

If the panel has an [HTTP API](http-api.md), the same tokens work there. A program sends its token in the `Authorization` header of each request:

```sh
curl -H "Authorization: Bearer $SHOP_TOKEN" https://shop.example.com/admin/api/orders
```

For an AI app that your team connects from the app's own settings, [OAuth](oauth.md) is easier, because the user has nothing to copy. You may offer both.

## Setting up the table

This command writes the tables for tokens and for the apps that connect through [OAuth](oauth.md):

```sh
laravel halogen:install --ai
```

You get the models and their migrations. Run `laravel migrate`, then pass the token model to the panel's `access_tokens` method:

```rs title="src/models/access_token.rs"
use halogen::ai::Grant;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

/// A team member's personal access token, with which an AI client such as Claude Code
/// acts as them, within the token's grant and never beyond their own policies.
#[model(table = "halogen_access_tokens")]
#[derive(halogen::AccessTokenStore)]
pub struct AccessToken {
    pub id: Ulid,
    pub user_id: i64,
    pub panel: String,
    pub name: String,
    #[serde(skip)]
    pub token_hash: String,
    pub scopes: Json<Grant>,
    pub expires_at: Timestamp,
    pub last_used_at: Option<Timestamp>,
    pub revoked_at: Option<Timestamp>,
    pub created_at: Timestamp,
}
```

If your user model isn't `crate::models::User`, name it with `#[access_token(user = ...)]` on the token model.

The table holds a hash of each token, never the token itself. The time of the last use is saved at most once a minute.

## Letting users create tokens

Users manage their tokens on their [profile page](../users/profile.md). To add this section to its form, use `AiAccess::new`:

```rs title="src/admin/pages/profile.rs" preview="A profile form with a name and an AI access section, which lists a token of the warehouse script and the connected client Claude, each with a Revoke button, beside a New token button."
use halogen::form::{AiAccess, Form, TextInput};

pub fn components(form: Form<Profile>) -> Form<Profile> {
    form.components((
        TextInput::new(Profile::name).required().max_length(255),
        AiAccess::new(),
    ))
}
```

**New token** asks for a name, what the token may do, the resources it may reach and when it expires. In a panel with tenants, the user also chooses the tenants. The form offers only what this user may do, and any other choice is refused with a `422`. If the user hasn't entered their password recently, Halogen asks for it first.

The token appears once, right after it is created. The user must copy it then, because nobody can read it again.

The section also lists the AI apps the user connected through [OAuth](oauth.md). If the panel has an MCP server, it shows the server's address. The section is empty in a panel that has neither tokens nor OAuth.

## Choosing what a token may do

A token has one or more scopes:

| Scope | In code | Lets the program |
|---|---|---|
| `read` | `Scope::Read` | List, read and search records |
| `write` | `Scope::Write` | Create and edit records, and change the links between them |
| `delete` | `Scope::Delete` | Delete records |
| `actions` | `Scope::Actions` | Run actions |

A scope covers every resource unless the user limits it to some. If a program asks for more, it gets a `403` that names the missing scope.

A scope never gives a user more than they already have. If staff may not delete orders, a token with `delete` can't delete them either. Your resource must also open the operation [to AI](resource-access.md) or [to scripts](http-api.md#opening-a-resource).

The profile page offers `write`, `delete` and `actions` to the users who can make use of them:

- A user who may create records in a resource is offered each of these scopes that the resource opens.
- For any other user, Halogen asks your policy about the 100 latest records they can reach. It offers `write` if they may update one of them, `delete` if they may delete one, and `actions` if they may run an opened action.

In a panel with tenants, a record of any of the user's tenants counts. A user who may do none of this is offered `read`.

### Creating a token in code

You may also create a token without the profile page, for example in a command that sets up the warehouse script:

```rs title="src/admin/ai_access.rs"
use halogen::ai::AccessTokens;
use laravel::time::ToSpan;

use crate::admin;
use crate::models::{AccessToken, User};

pub async fn warehouse_token(user: &User) -> laravel::Result<String> {
    let token = AccessTokens::<User>::of::<AccessToken>()
        .create(&admin::panel(), user, "Warehouse script")
        .grant(read_orders())
        .expires_in(7.days())
        .await?;
    Ok(token.plain_text().to_owned())
}
```

- `AccessTokens::of` opens the store of your token model. Its `create` method takes the panel, the user and the token.
- `grant` sets what the token may do. A token without a scope is refused.
- `expires_in` sets how long it lasts. By default, it lasts as long as the panel allows.
- `plain_text` returns the token to hand over, and `into_token` returns its details, such as its ID.

You can read the plain text only here. Hand it over at once and never write it to a log.

### Building a grant

A grant says what a token may do. You build one from scopes with `Grant::new`, and limit it to some resources with `only`:

```rs title="src/admin/ai_access.rs"
use halogen::ai::{Grant, Scope};

pub fn read_orders() -> Grant {
    Grant::new([Scope::Read]).only(["orders", "products"])
}
```

If the scopes don't all cover the same resources, list them one by one. This grant may read everything, but write only orders:

```rs title="src/admin/ai_access.rs"
use halogen::ai::{Grant, ResourceScope, Scope};

pub fn warehouse_grant() -> Grant {
    Grant::from_iter([
        ResourceScope::every(Scope::Read),
        ResourceScope::on(Scope::Write, "orders"),
    ])
}
```

In [OAuth](oauth.md), the same grant is written as `read write:orders`. You may also build it from such a text, with `"read write:orders".parse::<Grant>()`.

To look at a grant, for example in a listener, use these methods:

| Method | Tells you |
|---|---|
| `allows` | Whether it covers a scope on a resource. |
| `is_within` | Whether another grant covers all of it. |
| `needed` | Which scope a program should ask for to do something. |
| `scopes`, `tenants` | What it holds, and the tenants it is limited to, if any. |
| `is_empty` | Whether it holds no scope. |
| `ResourceScope::covers` | Whether one scope covers a resource. |

### Limiting a token to some tenants

In a [panel with tenants](../users/tenancy.md), a token works in every tenant the user belongs to, even those they join later. To limit it, use the `only_tenants` method:

```rs title="src/admin/ai_access.rs"
use halogen::ai::{Grant, Scope};

use crate::models::Store;

pub fn read_orders_of(store: &Store) -> laravel::Result<Grant> {
    Grant::new([Scope::Read])
        .only(["orders"])
        .only_tenants([store])
}
```

In any other tenant, the program gets a `404`. The grant remembers the tenant and not its address. If another tenant takes over the address, the token doesn't work there.

### One panel for each token

A token works only in the panel where it was created, even if two panels share the table. Another panel answers with a `401`, and doesn't list the token on its profile page. The `panel` column holds the panel's path, such as `/admin`, after its domain if it has one.

:::warning
If you move a panel to another path or domain, its tokens stop working. Update the `panel` column at the same time, or ask your users to create other tokens.
:::

A token from before 0.5 has no panel, and every panel refuses it. Fill in the panel that created it, only for the tokens that you are sure about:

```sql
UPDATE halogen_access_tokens SET panel = '/admin' WHERE id IN ('01jf8z7w2m3k4q5r6s7t8v9w0x', '01jf8z7w2m3k4q5r6s7t8v9w0y');
```

Revoke the others, and ask their owners to create new ones.

## Changing the lifetime and prefix

By default, a token lasts 90 days at most. To change this limit, use the `max_token_lifetime` method. The first example on this page allows 30 days.

The profile page offers 7, 30 and 90 days, and leaves out those above your limit. If your limit is below 7 days, it offers the limit itself. It suggests 30 days, or the longest time it offers.

Each token starts with `halogen_`. With `token_prefix`, you may choose a prefix of your own, which a tool that looks for leaked secrets can recognize. The tokens that already exist keep working.

Both are methods of `Mcp`, so you set them where you turn on the MCP server. A panel with only an HTTP API uses the defaults.

## Revoking a token

When a user chooses **Revoke** on their profile, the token stops working at the next request. A [queued action](../actions/queued-actions.md) that it already started still runs, as long as the user has access.

A [password reset](../users/password-reset.md#access-tokens-and-connected-apps) ends all of a user's tokens. If the user changes their password on the profile page, the tokens keep working.

### Letting an admin revoke tokens

When someone leaves, an admin may need to revoke their tokens. Nobody may do this until you add the ability to the policy of your users:

```rs title="src/policies/user.rs"
use crate::models::User;

pub struct UserPolicy;

impl UserPolicy {
    /// Admins end any colleague's tokens, such as a forgotten one of someone who
    /// left.
    pub fn revoke_ai_access(user: &User, _member: &User) -> bool {
        user.is_admin()
    }
}
```

The View page of a user then shows their tokens and connected apps. An admin can revoke them there, but can't create any.

### Revoking tokens in code

To end someone's access in code, list their tokens and revoke each one:

```rs title="src/admin/ai_access.rs"
use halogen::ai::AccessTokens;

use crate::admin;
use crate::models::{AccessToken, User};

/// Stops every token of `user`, such as someone who left, on behalf of `by`.
pub async fn revoke_tokens(by: &User, user: &User) -> laravel::Result<()> {
    let panel = admin::panel();
    let store = AccessTokens::<User>::of::<AccessToken>();
    for token in store.tokens(&panel, user).await? {
        store.revoke(&panel, by, user, &token.id).await?;
    }
    Ok(())
}
```

`tokens` returns the tokens that weren't revoked, the latest first. Expired ones are included. To leave those out, check `is_active`.

To find out whose token you received, for example in a route of your own, use `authenticate`. It accepts only a token that works in the panel you name.

### Cleaning up

Old tokens stay in the table until you clean up. The `laravel halogen:prune` command deletes those that expired or were revoked more than a day ago. The store's `prune` method does the same for access tokens only.

## Following what happens

Halogen dispatches an event when someone creates or revokes a token, or connects or disconnects an app, and when an app calls a tool. Listen to these [events](../reference/events.md) to keep a log or to warn your team:

| Event | When |
|---|---|
| `AccessTokenCreated`, `AccessTokenRevoked` | A token is created or revoked, or a password reset ends it. |
| `AiClientAuthorized`, `AiClientRevoked` | A user connects or disconnects an app, or a password reset disconnects it. |
| `AiScopeElevated` | A user gives a connected app more than it had. |
| `AiGrantRefused` | Halogen refuses a login from your [identity provider](oauth.md#enterprise). |
| `AiToolCalled` | An app [calls a tool](mcp-server.md#following-what-apps-do), such as the one that lists records. |

No event holds the token itself. Creating or revoking a token in your own code dispatches the same events.

## Available methods

| Option | Method | Does |
|---|---|---|
| Tokens | `Panel::access_tokens` | Accepts access tokens, and sets where they are kept. |
| Lifetime | `Mcp::max_token_lifetime` | Limits how long a token lasts, 90 days by default. |
| Prefix | `Mcp::token_prefix` | Sets the start of each token, `halogen_` by default. |
| Profile section | `form::AiAccess::new` | Lets users manage their tokens and connected apps. |
| In code | `AccessTokens::of`, `create`, `tokens`, `revoke`, `authenticate`, `prune` | Work with tokens without the profile page. |
| A token to create | `grant`, `expires_in`, `plain_text`, `into_token` | Sets what the token may do and for how long, and returns it once. |
| Grant | `Grant::new`, `only`, `only_tenants` | Chooses scopes, resources and tenants. |
| Mixed scopes | `Grant::from_iter`, `ResourceScope::every`, `ResourceScope::on`, `parse` | Gives each scope resources of its own. |
| Admins | `revoke_ai_access` in the policy | Lets some users revoke the tokens of others. |
