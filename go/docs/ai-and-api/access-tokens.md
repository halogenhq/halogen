# Access Tokens

Let users create tokens for their scripts and AI apps, limit what each token may do, and revoke them.

## Introduction

An access token lets a script or an AI app work as one of your users, without their password. The user creates it on their profile page, chooses what it may do and may revoke it at any time. To accept tokens, call the panel's `AccessTokens` method. Here, they work on the [MCP server](mcp-server.md):

```go title="admin/panel.go"
import (
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/mcp"

	"shop/models"
)

// AccessTokens keeps the tokens that the team creates, each for a month at
// most.
var AccessTokens = ai.NewAccessTokens("halogen_access_tokens").
	Prefix("shop_").
	MaxLifetime(30 * 24 * time.Hour)

// WithTokens lets a client with a token call the panel's MCP server.
func WithTokens(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.AccessTokens(AccessTokens).MCP(mcp.New())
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

You get the migrations. Run `laravel migrate`, then pass the name of the table to `ai.NewAccessTokens`, and the result to the panel's `AccessTokens` method. This is the migration:

```go title="database/migrations/create_access_tokens_table.go"

func createAccessTokensTable(ctx context.Context) error {
	return schema.Create(ctx, "halogen_access_tokens", func(table *schema.Blueprint) {
		table.ULID("id").Primary()
		table.ForeignID("user_id").Constrained().CascadeOnDelete()
		table.String("panel")
		table.String("name")
		table.String("token_hash").Length(64)
		table.JSON("scopes")
		table.Timestamp("expires_at")
		table.Timestamp("last_used_at").Nullable()
		table.Timestamp("revoked_at").Nullable()
		table.Timestamp("created_at")

		table.Index("token_hash")
		table.Index("user_id", "created_at")
	})
}

```

The table holds a hash of each token, never the token itself. The time of the last use is saved at most once a minute.

## Letting users create tokens

Users manage their tokens on their [profile page](../users/profile.md). To add this section to its form, use `form.NewAIAccess`:

```go title="admin/profile.go" preview="A profile form with a name and an AI access section, which lists a token of the warehouse script and the connected client Claude, each with a Revoke button, beside a New token button."

// ProfileForm lets a member of the team manage their own tokens and clients.
func ProfileForm(p *admin.Profile) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required().MaxLength(255),
		form.NewAIAccess(),
	)
}

```

**New token** asks for a name, what the token may do, the resources it may reach and when it expires. In a panel with tenants, the user also chooses the tenants. The form offers only what this user may do, and any other choice is refused with a `422`. If the user hasn't entered their password recently, Halogen asks for it first.

The token appears once, right after it is created. The user must copy it then, because nobody can read it again.

The section also lists the AI apps the user connected through [OAuth](oauth.md). If the panel has an MCP server, it shows the server's address. The section is empty in a panel that has neither tokens nor OAuth.

## Choosing what a token may do

A token has one or more scopes:

| Scope | In code | Lets the program |
|---|---|---|
| `read` | `ai.ScopeRead` | List, read and search records |
| `write` | `ai.ScopeWrite` | Create and edit records, and change the links between them |
| `delete` | `ai.ScopeDelete` | Delete records |
| `actions` | `ai.ScopeActions` | Run actions |

A scope covers every resource unless the user limits it to some. If a program asks for more, it gets a `403` that names the missing scope.

A scope never gives a user more than they already have. If staff may not delete orders, a token with `delete` can't delete them either. Your resource must also open the operation [to AI](resource-access.md) or [to scripts](http-api.md#opening-a-resource).

The profile page offers `write`, `delete` and `actions` to the users who can make use of them:

- A user who may create records in a resource is offered each of these scopes that the resource opens.
- For any other user, Halogen asks your policy about the 100 latest records they can reach. It offers `write` if they may update one of them, `delete` if they may delete one, and `actions` if they may run an opened action.

In a panel with tenants, a record of any of the user's tenants counts. A user who may do none of this is offered `read`.

### Creating a token in code

You may also create a token without the profile page, for example in a command that sets up the warehouse script:

```go title="admin/ai_access.go"
import (
	"context"
	"time"

	"halogenhq.dev/halogen/ai"

	"shop/models"
)

// WarehouseToken creates a token of user's for the warehouse script.
func WarehouseToken(ctx context.Context, user *models.User) (string, error) {
	token, err := AccessTokens.Create(ctx, "/admin", user.AuthIdentifier(), ai.TokenOptions{
		Name:      "Warehouse script",
		Grant:     ReadOrders(),
		ExpiresIn: 7 * 24 * time.Hour,
	})
	if err != nil {
		return "", err
	}

	return token.PlainText(), nil
}

```

- `Create` takes the panel, the ID of the user and the options.
- `Grant` sets what the token may do. A token without a scope is refused.
- `ExpiresIn` sets how long it lasts. By default, it lasts as long as the panel allows.
- `PlainText` returns the token to hand over. Its details, such as its ID, are fields of the same value.

You can read the plain text only here. Hand it over at once and never write it to a log.

The second argument is the panel's path. If the panel has a domain, put it before the path, as in `shop.example.com/admin`.

### Building a grant

A grant says what a token may do. You build one from scopes with `ai.NewGrant`, and limit it to some resources with `Only`:

```go title="admin/ai_access.go"
import "halogenhq.dev/halogen/ai"

// ReadOrders lets a client read the orders and the products, and nothing
// else.
func ReadOrders() ai.Grant {
	return ai.NewGrant(ai.ScopeRead).Only("orders", "products")
}

```

If the scopes don't all cover the same resources, list them one by one. This grant may read everything, but write only orders:

```go title="admin/ai_access.go"
import "halogenhq.dev/halogen/ai"

// WarehouseGrant reads every resource and writes the orders alone.
func WarehouseGrant() ai.Grant {
	return ai.GrantOf(
		ai.ResourceScope{Scope: ai.ScopeRead},
		ai.ResourceScope{Scope: ai.ScopeWrite, Resource: "orders"},
	)
}

```

In [OAuth](oauth.md), the same grant is written as `read write:orders`. You may also build it from such a text, with `ai.ParseGrant`.

To look at a grant, for example in a listener, use these methods:

| Method | Tells you |
|---|---|
| `Allows` | Whether it covers a scope on a resource. |
| `IsWithin` | Whether another grant covers all of it. |
| `Needed` | Which scope a program should ask for to do something. |
| `Scopes`, `Tenants` | What it holds, and the tenants it is limited to, if any. |
| `IsEmpty` | Whether it holds no scope. |
| `ResourceScope.Covers` | Whether one scope covers a resource. |

### Limiting a token to some tenants

In a [panel with tenants](../users/tenancy.md), a token works in every tenant the user belongs to, even those they join later. To limit it, use the `OnlyTenants` method:

```go title="admin/ai_access.go"
import (
	"halogenhq.dev/halogen/ai"

	"shop/models"
)

// ReadOrdersOf lets a client read the orders of one store.
func ReadOrdersOf(store *models.Store) (ai.Grant, error) {
	return ai.NewGrant(ai.ScopeRead).Only("orders").OnlyTenants(store)
}

```

In any other tenant, the program gets a `404`. The grant remembers the tenant and not its address. If another tenant takes over the address, the token doesn't work there.

If you only have the IDs of the tenants, use `OnlyTenantIDs`. It takes them as a grant's `Tenants` method returns them.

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

By default, a token lasts 90 days at most. To change this limit, use the `MaxLifetime` method. The first example on this page allows 30 days.

The profile page offers 7, 30 and 90 days, and leaves out those above your limit. If your limit is below 7 days, it offers the limit itself. It suggests 30 days, or the longest time it offers.

Each token starts with `halogen_`. With `Prefix`, you may choose a prefix of your own, which a tool that looks for leaked secrets can recognize. The tokens that already exist keep working.

Both are methods of the store that `ai.NewAccessTokens` returns.

## Revoking a token

When a user chooses **Revoke** on their profile, the token stops working at the next request. A [queued action](../actions/queued-actions.md) that it already started still runs, as long as the user has access.

A [password reset](../users/password-reset.md#access-tokens-and-connected-apps) ends all of a user's tokens. If the user changes their password on the profile page, the tokens keep working.

### Letting an admin revoke tokens

When someone leaves, an admin may need to revoke their tokens. Nobody may do this until you add the ability to the policy of your users:

```go title="policies/users.go"
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"

	"shop/models"
)

// RevokeAIAccess lets an admin end any colleague's tokens, such as a
// forgotten one of someone who left.
func RevokeAIAccess(*models.User) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role == models.RoleAdmin {
			return nil
		}

		return auth.Deny("Only an admin revokes a colleague's AI access.")
	}
}

// UserPolicy is what the resource of the users passes to Policy, beside its other abilities.
var UserPolicy = halogen.Policy[models.User, models.User]{RevokeAIAccess: RevokeAIAccess}

```

The View page of a user then shows their tokens and connected apps. An admin can revoke them there, but can't create any.

The ability belongs to the policy of the resource that lists your users. Until you set it there, nobody sees the tokens of others.

### Revoking tokens in code

To end someone's access in code, list their tokens and revoke each one:

```go title="admin/ai_access.go"

// RevokeTokens stops every token of user, such as someone who left, on behalf of by.
func RevokeTokens(ctx context.Context, by, user *models.User) error {
	id := user.AuthIdentifier()
	tokens, err := AccessTokens.List(ctx, "/admin", id)
	if err != nil {
		return err
	}
	for _, token := range tokens {
		if _, err := AccessTokens.Revoke(ctx, "/admin", by.AuthIdentifier(), id, token.ID); err != nil {
			return err
		}
	}

	return nil
}

```

`List` returns the tokens that weren't revoked, the latest first. Expired ones are included. To leave those out, check `ExpiresAt`.

To find out whose token you received, for example in a route of your own, use `Authenticate`. It accepts only a token that works in the panel you name.

### Cleaning up

Old tokens stay in the table until you clean up. The `laravel halogen:prune` command deletes those that expired or were revoked more than a day ago. The store's `Prune` method does the same for access tokens only.

## Following what happens

Halogen dispatches an event when someone creates or revokes a token, or connects or disconnects an app, and when an app calls a tool. Listen to these [events](../reference/events.md) to keep a log or to warn your team:

| Event | When |
|---|---|
| `AccessTokenCreated`, `AccessTokenRevoked` | A token is created or revoked, or a password reset ends it. |
| `ClientAuthorized`, `ClientRevoked` | A user connects or disconnects an app, or a password reset disconnects it. |
| `ScopeElevated` | A user gives a connected app more than it had. |
| `GrantRefused` | Halogen refuses a login from your [identity provider](oauth.md#enterprise). |
| `halogen.AIToolCalled` | An app [calls a tool](mcp-server.md#following-what-apps-do), such as the one that lists records. |

No event holds the token itself. Creating or revoking a token in your own code dispatches the same events.

## Available methods

| Option | Method | Does |
|---|---|---|
| Tokens | `Panel.AccessTokens`, `ai.NewAccessTokens` | Accepts access tokens, and sets where they are kept. |
| Lifetime | `AccessTokens.MaxLifetime` | Limits how long a token lasts, 90 days by default. |
| Prefix | `AccessTokens.Prefix` | Sets the start of each token, `halogen_` by default. |
| Profile section | `form.NewAIAccess` | Lets users manage their tokens and connected apps. |
| In code | `Create`, `List`, `Revoke`, `Authenticate`, `Prune` | Work with tokens without the profile page. |
| A token to create | `ai.TokenOptions`, `PlainText` | Sets what the token may do and for how long, and returns it once. |
| Grant | `ai.NewGrant`, `Only`, `OnlyTenants`, `OnlyTenantIDs` | Chooses scopes, resources and tenants. |
| Mixed scopes | `ai.GrantOf`, `ai.ResourceScope`, `ai.ParseGrant` | Gives each scope resources of its own. |
| Admins | `RevokeAIAccess` in `Policy` | Lets some users revoke the tokens of others. |
