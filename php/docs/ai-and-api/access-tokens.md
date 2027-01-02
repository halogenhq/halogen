# Access Tokens

Let users create tokens for their scripts and AI apps, limit what each token may do, and revoke them.

## Introduction

An access token lets a script or an AI app work as one of your users, without their password. The user creates it on their profile page, chooses what it may do and may revoke it at any time. To accept tokens, call the panel's `accessTokens` method. Here, they work on the [MCP server](mcp-server.md):

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Mcp\Mcp;

->accessTokens()
->maxTokenLifetime(30)
->mcp(Mcp::make());
```

If the panel has an [HTTP API](http-api.md), the same tokens work there. A program sends its token in the `Authorization` header of each request:

```sh
curl -H "Authorization: Bearer $SHOP_TOKEN" https://shop.example.com/admin/api/orders
```

For an AI app that your team connects from the app's own settings, [OAuth](oauth.md) is easier, because the user has nothing to copy. You may offer both.

## Setting up the table

Halogen keeps its tokens with Laravel Sanctum. These commands install it and create the tables for tokens and for the apps that connect through [OAuth](oauth.md):

```sh
composer require laravel/sanctum
php artisan vendor:publish --tag=halogen-ai-migrations
php artisan migrate
```

The table holds a hash of each token, never the token itself. The time of the last use is saved at most once a minute.

## Letting users create tokens

Users manage their tokens on their [profile page](../users/profile.md). To add this section to its form, use `AiAccess::make`:

```php title="app/Admin/Pages/ProfilePage.php" preview="A profile form with a name and an AI access section, which lists a token of the warehouse script and the connected client Claude, each with a Revoke button, beside a New token button."
use Halogen\Eloquent\Columns;
use Halogen\Form\AiAccess;
use Halogen\Form\Form;
use Halogen\Form\TextInput;

public function form(Columns $data): Form
{
    return Form::make([
        TextInput::make($data->name)->required()->maxLength(255),
        AiAccess::make(),
    ]);
}
```

**New token** asks for a name, what the token may do, the resources it may reach and when it expires. In a panel with tenants, the user also chooses the tenants. The form offers only what this user may do, and any other choice is refused with a `422`. If the user hasn't entered their password recently, Halogen asks for it first.

The token appears once, right after it is created. The user must copy it then, because nobody can read it again.

The section also lists the AI apps the user connected through [OAuth](oauth.md). If the panel has an MCP server, it shows the server's address. The section is empty in a panel that has neither tokens nor OAuth.

## Choosing what a token may do

A token has one or more scopes:

| Scope | In code | Lets the program |
|---|---|---|
| `read` | `AiScope::Read` | List, read and search records |
| `write` | `AiScope::Write` | Create and edit records, and change the links between them |
| `delete` | `AiScope::Delete` | Delete records |
| `actions` | `AiScope::Actions` | Run actions |

A scope covers every resource unless the user limits it to some. If a program asks for more, it gets a `403` that names the missing scope.

A scope never gives a user more than they already have. If staff may not delete orders, a token with `delete` can't delete them either. Your resource must also open the operation [to AI](resource-access.md) or [to scripts](http-api.md#opening-a-resource).

The profile page offers `write`, `delete` and `actions` to the users who can make use of them:

- A user who may create records in a resource is offered each of these scopes that the resource opens.
- For any other user, Halogen asks your policy about the 100 latest records they can reach. It offers `write` if they may update one of them, `delete` if they may delete one, and `actions` if they may run an opened action.

In a panel with tenants, a record of any of the user's tenants counts. A user who may do none of this is offered `read`.

### Creating a token in code

You may also create a token without the profile page, for example in a command that sets up the warehouse script:

```php title="app/Console/Commands/CreateWarehouseToken.php"
use App\Models\User;
use Halogen\Ai\AccessTokens;
use Halogen\Ai\Grant;
use Halogen\Schema\AiScope;
use Illuminate\Console\Command;

final class CreateWarehouseToken extends Command
{
    protected $signature = 'shop:warehouse-token {email}';

    public function handle(AccessTokens $tokens): void
    {
        $token = $tokens->create(
            panel: 'admin',
            user: User::query()->where('email', $this->argument('email'))->firstOrFail(),
            name: 'Warehouse script',
            grant: Grant::make(AiScope::Read)->only(['orders']),
            expiresAt: now()->addWeek(),
        );

        $this->line($token->plainText);
    }
}
```

- `create` takes the panel's ID, the user, a name, the grant and the time when the token expires.
- The grant sets what the token may do.
- If you pass no time, the token lasts for 30 days, or for your limit if that is shorter.
- `plainText` is the token to hand over. Its details, such as its ID, are in `token`.

You can read the plain text only here. Hand it over at once and never write it to a log.

### Building a grant

A grant says what a token may do. You build one from scopes with `Grant::make`, and limit it to some resources with `only`:

```php title="app/Ai/Grants.php"
return Grant::make(AiScope::Read)->only(['orders', 'products']);
```

If the scopes don't all cover the same resources, build a grant for each and join them with the `with` method. This grant may read everything, but write only orders:

```php title="app/Ai/Grants.php"
return Grant::make(AiScope::Read)->with(Grant::make(AiScope::Write)->only(['orders']));
```

In [OAuth](oauth.md), the same grant is written as `read write:orders`.

A listener gets the same grant as text. The `abilities` of its [event](#following-what-happens) hold the scopes, such as `read` or `write:orders`, and `tenants` holds the keys of the tenants.

### Limiting a token to some tenants

In a [panel with tenants](../users/tenancy.md), a token works in every tenant the user belongs to, even those they join later. To limit it, use the `onlyTenants` method:

```php title="app/Ai/Grants.php"
return Grant::make(AiScope::Read)->only(['orders'])->onlyTenants([$store]);
```

In any other tenant, the program gets a `404`. The grant remembers the tenant and not its address. If another tenant takes over the address, the token doesn't work there.

### One panel for each token

A token works only in the panel where it was created, even if two panels share the table. Another panel answers with a `401`, and doesn't list the token on its profile page. The `panel` column holds the panel's ID, such as `admin`.

:::warning
If you change the ID of a panel, its tokens stop working. Update the `panel` column at the same time, or ask your users to create other tokens.
:::

## Changing the lifetime and prefix

By default, a token lasts 90 days at most. To change this limit, use the `maxTokenLifetime` method. The first example on this page allows 30 days.

The profile page offers 7, 30 and 90 days, and leaves out those above your limit. If your limit is below 7 days, it offers the limit itself. It suggests 30 days, or the longest time it offers.

Each token starts with `halogen_` and ends with a checksum, so a tool that looks for leaked secrets can recognize it.

## Revoking a token

When a user chooses **Revoke** on their profile, the token stops working at the next request. A [queued action](../actions/queued-actions.md) that it already started still runs, as long as the user has access.

A [password reset](../users/password-reset.md#access-tokens-and-connected-apps) ends all of a user's tokens. If the user changes their password on the profile page, the tokens keep working.

### Letting an admin revoke tokens

When someone leaves, an admin may need to revoke their tokens. Nobody may do this until you add the ability to the policy of your users:

```php title="app/Policies/UserPolicy.php"
use App\Models\User;

/** Admins end any colleague's tokens, such as a forgotten one of someone who left. */
public function revokeAiAccess(User $user, User $member): bool
{
    return $user->isAdmin();
}
```

The View page of a user then shows their tokens and connected apps. An admin can revoke them there, but can't create any.

### Revoking tokens in code

To end someone's access in code, list their tokens and revoke each one:

```php title="app/Ai/RevokeTokens.php"
foreach ($tokens->of('admin', $user)->get() as $token) {
    $tokens->revoke('admin', $user, $token->id);
}
```

The query of `of` returns the tokens that weren't revoked, the latest first. Expired ones are included. To leave those out, add a condition on `expires_at`.

### Cleaning up

Old tokens stay in the table until you clean up. The `php artisan halogen:prune` command deletes those that expired more than a day ago. A token that you revoke is deleted at once.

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
| Tokens | `Panel::accessTokens` | Accepts access tokens, and sets where they are kept. |
| Lifetime | `Panel::maxTokenLifetime` | Limits how long a token lasts, 90 days by default. |

| Profile section | `Form\AiAccess::make` | Lets users manage their tokens and connected apps. |
| In code | `AccessTokens::create`, `of`, `revoke` | Work with tokens without the profile page. |
| A token to create | The arguments of `create`, `plainText`, `token` | Sets what the token may do and for how long, and returns it once. |
| Grant | `Grant::make`, `only`, `onlyTenants` | Chooses scopes, resources and tenants. |
| Mixed scopes | `with` | Gives each scope resources of its own. |
| Admins | `revokeAiAccess` in the policy | Lets some users revoke the tokens of others. |
