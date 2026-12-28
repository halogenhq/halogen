# Users

Decide who may open your panel, and choose the login, account and store features your team needs.

## Introduction

This section is about the people who use your panel: how they log in, what each of them may do, and which records they see.

Your panel uses the users that your application already has. It takes the same user type that your session loads, as in `halogen.Panel[models.User]`. You say who may open the panel, then add the account pages that your team needs. Here, your team may also reset a forgotten password and edit their profile:

```go title="admin/panel.go" preview="The login form of the panel, with an Email address field, a Password field with a button that reveals it, and a Remember me checkbox."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel lets team members reset a forgotten password and edit their profile.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).PasswordReset().Profile(ProfilePage())
}

```

You don't have to write a login page. Every panel comes with one, and a guest sees it before any protected page. You may also [open some pages to guests](authorization.md#guest-access), or use [your application's login page](login.md#using-your-applications-login-page) instead.

### Users in a table of their own

What the panel keeps for a user, such as a saved view, has a foreign key to the table of your users.

`halogen:install` takes the table from the model that you pass to `console.New`, and the type of the key from `models/user.go`. If the model has a `TableName` method, the migrations point at that table. A migration that you wrote before you moved your users still points at `users`, so change its foreign key.

## Panel access

A user of your application can't open the panel until you let them in. You decide who may, usually with a policy method. This one lets in the admins and the staff:

```go title="policies/admin.go"
import (
	"context"

	"go.laravel.com/auth"

	"shop/models"
)

// ViewPanel lets the shop's team into the admin panel, beside what each
// resource's policy lets them do there.
func ViewPanel() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin || user.Role == models.RoleStaff)
	}
}

```

Pass the rule to `halogen.NewPanel` when you create the panel:

```go title="admin/panel.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel at /admin, which lets in the users whom
// policies.ViewPanel admits.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New())
}

```

Halogen checks the rule at login and on every request to a protected page. If you take a colleague off the team, they lose the panel on their next click, even with the page open.

If your rule refuses someone at login, they read the same message as for a wrong password. This way the form never tells a stranger which accounts exist. While `APP_DEBUG` is on, the message says that your rule refused them. In production, you may read [the real reason](../reference/events.md#reading-why-a-login-failed) in your log.

### Explaining a refusal

Someone may already be logged in through another part of your application. If your rule refuses them, the panel answers with a `403` page. You may tell them why using `auth.Deny`:

```go title="policies/admin.go"
import (
	"context"

	"go.laravel.com/auth"

	"shop/models"
)

// ViewPanel lets the admins in, and tells anyone else why they can't enter.
func ViewPanel() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role != models.RoleAdmin {
			return auth.Deny("Only an admin may use this panel.")
		}

		return nil
	}
}

```

To answer with another status, return `auth.DenyWithStatus`, as in `return auth.DenyWithStatus(410)`. To hide that the panel exists, `return auth.DenyAsNotFound()` answers with a `404`.

### Opening a panel during development

While you build a panel, you may want to let in anyone with an account, but only in the local and testing environments. Check the environment in the rule. This one also asks for a verified email address:

```go title="policies/admin.go"
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/config"

	"shop/models"
)

// ViewPanel lets in every verified account on a developer's machine and in
// the tests, and nobody in any other environment.
func ViewPanel() auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		env := config.From(ctx).App.Env

		return auth.Allow((env == config.Local || env == config.Testing) && user.EmailVerifiedAt != nil)
	}
}

```

### Testing the rule

Test this rule, as it guards the whole panel. Request a page as a member of the staff, then as a guest:

```go title="tests/access_test.go"
import (
	"testing"

	"go.laravel.com/model"

	"shop/models"
	"shop/tests"
)

func TestTheWholeTeamOpensThePanel(t *testing.T) {
	client := tests.New(t)
	staff, err := model.Query[models.User]().WhereEq("role", models.RoleStaff).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	client.ActingAs(&staff).Get("/admin/orders").AssertOK()
	client.Get("/admin/orders").AssertRedirect("/admin/login")
}

```

## Deciding what each user may do

Once a user is in, your policies decide what they may do. In a store, for example, the staff may ship an order while only an admin may change a product.

- [Authorization](authorization.md) shows how to limit the records, the fields and the actions that a user reaches.
- [Policies](policies.md) lists the method behind each operation, such as creating or deleting a record.

## Accounts

You turn on each account page with a method of the panel. Add the ones that your team needs:

- [Login](login.md): change the form and its limits, or use your application's own login page.
- [Registration](registration.md): let colleagues create their own account and verify their email address.
- [Password Reset](password-reset.md): email a link to someone who forgot their password.
- [Inviting Colleagues](inviting-colleagues.md): create an account for someone and email them an invitation.
- [Profile](profile.md): let users edit their details, change their password and delete their account.
- [Social Login](social-login.md): add buttons for GitHub, Google and other providers.
- [Company Login](company-login.md): use the accounts and the groups of your company.
- [Multi-Factor Authentication](multi-factor-authentication.md): ask for a code or a passkey as a second step.
- [Impersonation](impersonation.md): let an admin see the panel as a colleague does.

## Several stores in one panel

If your users work for more than one store, [tenancy](tenancy.md) keeps the records of each store apart. You may then let users open a store themselves, give each store its own domain and [charge for it](tenant-domains-and-billing.md).

## Available methods

| Option | Method | Does |
|---|---|---|
| Access rule | `halogen.NewPanel` | Decide who may open the panel. |
| Refusal | `auth.Deny`, `auth.DenyWithStatus`, `auth.DenyAsNotFound` | Refuse a user with a reason. |
