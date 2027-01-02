# Impersonation

Let an admin open the panel as a colleague, and return to their own account when they are done.

## Introduction

A colleague says that a button is missing. Instead of asking for a screenshot, an admin may open the panel as that colleague and look for themselves.

Impersonation is off by default. You turn it on using the panel's `Impersonation` method:

```go title="admin/panel.go"
Impersonation().
Resources(Team())
```

You also need to say who may do it, and to add a button to your list of users. The next two sections show how.

## Choosing who may impersonate

You decide this on your user model, by implementing `accounts.HasImpersonation`. In this example, only the admins may act as someone else:

```go title="models/accounts.go"

// CanImpersonate lets an admin see the panel as a colleague sees it.
func (u *User) CanImpersonate() bool {
	return u.Role == RoleAdmin
}

```

If impersonation is on and your user has no `CanImpersonate` method, the panel fails to boot.

### Protecting some users

By default, nobody may act as a user who may impersonate others. This means that an admin can't act as another admin.

You may choose the users yourself with a `CanBeImpersonated` method. In this example, only the staff may be impersonated, whatever roles you add later:

```go title="models/accounts.go"

// CanBeImpersonated lets an admin act as the staff alone.
func (u *User) CanBeImpersonated() bool {
	return u.Role == RoleStaff
}

```

Three rules always apply:

- The colleague must be allowed to [open the panel](index.md#panel-access).
- A user can't act as themselves.
- Nobody may start a second impersonation during the first.

## Adding the button

Add the action from `accounts.NewImpersonateAction` to the resource of your panel's users, beside its other actions:

```go title="admin/team.go" preview="A team list with a mask button in each row, which logs in as that member."
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

var panels = halogen.For[models.User]()

func managesTeam() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

func nobody() auth.Ability[models.User] {
	return func(context.Context, *models.User) error { return auth.Allow(false) }
}

// Team is the list of the team, whose members join and leave elsewhere.
func Team() *halogen.Resource[models.User, models.User] {
	return panels.NewResource[models.User]().
		Slug("team").
		RecordTitleAttribute(func(u *models.User) *string { return &u.Name }).
		Policy(halogen.Policy[models.User, models.User]{
			Owner:   "TeamPolicy",
			ViewAny: managesTeam,
			Create:  nobody,
			Update:  func(*models.User) auth.Ability[models.User] { return managesTeam() },
			Delete:  func(*models.User) auth.Ability[models.User] { return nobody() },
		}).
		Form(func(u *models.User) *form.Form {
			return form.New(form.NewTextInput(&u.Name).Required().MaxLength(255))
		}).
		Table(func(u *models.User) *table.Table {
			return table.New(
				table.NewTextColumn(&u.Name).Searchable(),
				table.NewTextColumn(&u.Email),
			)
		}).
		RecordActions(action.NewEditAction(), accounts.NewImpersonateAction())
}

```

The action only works on this resource, as it needs a user of the panel. The panel fails to boot if you add it to another resource, or if impersonation is off.

A click opens the panel as the colleague, through a signed link. The link works for one minute, and only for the admin who pressed the button. Halogen checks every rule again as it opens. Each admin may open six of these links per minute, and so may all the admins on one network together.

## Working as a colleague

While an admin acts as a colleague, a banner on every page says **Acting as Sam Rivera**. The panel shows what the colleague sees: their policies, their records and their menu.

The admin isn't asked for the colleague's [second factor](multi-factor-authentication.md) in the panel where they started. An action that [asks who the user is](profile.md) still asks for the colleague's second factor, or for their password if they have none, so the admin can't run it. The admin also can't see or log out the colleague's [devices](profile.md#devices), delete the colleague's account, [allow an app](../ai-and-api/oauth.md) or use the [assistant](../ai-and-api/index.md).

To go back, the admin presses **Return to your account** in the banner, which leads back to the panel where they started. Logging out instead ends the whole session.

Halogen also checks the admin's own account on every request. If their password changes, or they may no longer impersonate or open the panel where they started, the session ends. This also applies while they work in another panel.

## Keeping a record

Halogen dispatches an `ImpersonationStarted` event and an `ImpersonationStopped` event. Both hold the ID of the admin as `Actor` and of the colleague as `Impersonated`, and the [events page](../reference/events.md) lists their other fields.

The [activity log](../resources/activity-log.md) keeps who acted as whom. What the admin does as the colleague is in the log under both names, such as "Sam Rivera, by Minh Nguyen". In your own code, [the origin](../reference/events.md#reading-the-origin) of an event holds the admin's ID.

Neither switch counts as a login, so neither the panel's own `LoggedIn` event nor Laravel's `auth.LoggedIn` is dispatched.

## Testing it

You may write a test that acts as a colleague, goes back, and checks that the events were dispatched:

```go title="admin/team_test.go"
import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/eventtest"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/halogentest"

	"shop/tests"
)

func TestAdminReturnsFromStaffAccount(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{Panel()}
	}))
	events := eventtest.New(client)
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.PostJSON("/admin/login", map[string]string{
		"email": "admin@example.com", "password": "password",
	}).AssertRedirect("/admin")

	browser.PostJSON("/admin/team/1/actions/impersonate", map[string]any{}).AssertForbidden()
	run := browser.WithHeader("X-Inertia", "true").
		PostJSON("/admin/team/2/actions/impersonate", map[string]any{})
	browser.Get(halogentest.ImpersonationURL(t, run)).AssertRedirect("/admin")
	halogentest.AssertSecurityEvent(t, events, func(e accounts.ImpersonationStarted) bool {
		return e.Actor == "1" && e.Impersonated == "2"
	})
	halogentest.AssertImpersonating(t, browser.Get("/admin").AssertOK(),
		"Sam Rivera", "http://example.com/admin/impersonation")
	browser.Get("/admin/team").AssertForbidden()

	browser.Delete("/admin/impersonation").AssertRedirect("/admin")
	restored := browser.Get("/admin/team").AssertOK().AssertProp("auth.user.name", "Olivia Martin")
	halogentest.AssertNotImpersonating(t, restored)
	halogentest.AssertSecurityEvent(t, events, func(e accounts.ImpersonationStopped) bool {
		return e.Actor == "1" && e.Impersonated == "2"
	})
}

```

## Available methods

| Option | Method | Does |
|---|---|---|
| Turn it on | `Impersonation` | Let users of the panel act as others. |
| Who may | `CanImpersonate` | Choose who may act as someone else. |
| As whom | `CanBeImpersonated` | Choose the users they may act as. |

| Button | `accounts.NewImpersonateAction` | Start from the list of users. |
