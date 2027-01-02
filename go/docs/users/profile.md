# Profile

Let users edit their own details, change their password or email address, log out other devices, and delete their account.

## Introduction

A profile is the page where users edit their own account. You decide what it shows. Create one with this command:

```shell
laravel make:halogen-page Profile --profile
```

It is a [page with a form](../panels/custom-pages.md). `MountFunc` fills the form for the user who is logged in, and `SubmitFunc` saves it. This one edits their name:

```go title="admin/profile.go" preview="A profile form with one Name field holding Olivia Martin."
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Profile holds the name that a team member edits.
type Profile struct {
	Name string `json:"name"`
}

// ProfilePage lets a team member edit their own name.
func ProfilePage() *halogen.Page[Profile, models.User] {
	return halogen.NewPage[Profile]("Profile", policies.ViewPanel).
		Form(func(p *Profile) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		MountFunc(func(_ context.Context, user *models.User) (*Profile, error) {
			return &Profile{Name: user.Name}, nil
		}).
		SubmitFunc(saveProfile)
}

func saveProfile(ctx context.Context, user *models.User, profile Profile) (*halogen.Notification, error) {
	if err := model.Update(ctx, user, db.Values{"name": profile.Name}); err != nil {
		return nil, err
	}

	return halogen.NewNotification("Profile saved.").Status(schema.StatusSuccess), nil
}

```

Pass it to the panel's `Profile` method:

```go title="admin/panel.go"
Profile(ProfilePage())
```

The page becomes the first link of the user menu, and stays out of the sidebar.

Below your form, Halogen adds the sections that you don't have to write. Every profile has one to change the password, unless the panel is [without a password login](login.md#logging-in-without-a-password). [Second factors](multi-factor-authentication.md) and [account deletion](#delete-the-account) add theirs when you turn them on, and so does the switch of the [discussions' emails](../panels/collaboration.md#mute). A form of plain fields stands under the title "Your details". From three sections on, links at the top of the page lead to each one.

If your users connect scripts or AI clients, you may also add `form.NewAIAccess` to the form. It lists their [access tokens](../ai-and-api/access-tokens.md).

## Changing the password

In the "Update password" section, a user types their current password once and the one they want twice. The section has its own button, so it doesn't save the rest of the profile. The button sends a `PUT` request to `/admin/password`.

Changing the password logs the user out of their other devices. Their access tokens and connected apps keep working. Only a [password reset](password-reset.md#access-tokens-and-connected-apps) ends those.

A user may try five times a minute, so nobody can guess the password at an unlocked computer.

## Logging out other devices

A user who lost a phone, or stayed logged in on a colleague's computer, may log it out from their profile. The "Devices" section lists where they are logged in. This device comes first, then the ones they used last. Each has its browser, its system, its IP address and the time it was last active. The section shows up to 50 devices and counts the rest.

The list reads Laravel's `sessions` table, so it needs the `database` session driver:

```ini {title=".env"}
SESSION_DRIVER=database
```

With another driver, the section has its button alone.

A session holds its user's ID without their type. If your panels or your other pages log in several types of user, the section has its button alone.

**Log out other devices** asks for the user's password, then ends every session but this one. The tries count toward the five a minute of the password section. Access tokens and connected apps keep working. A user without a password sees the list alone, and so does everyone if the panel is [without a password login](login.md#logging-in-without-a-password).

A few things about the list may surprise a user:

- A page that refreshes itself doesn't count as activity, so a device with an open tab may look idle.
- A device leaves the list when its session ends. If the user checked "Remember me" there, the browser logs them back in on the next visit. The button ends that too.
- Behind a load balancer, every device may have the same address. [Tell Laravel which proxies you trust](../production/deployment.md#trusting-your-proxy-and-hosts).
- A colleague who is [impersonating](impersonation.md) the user is one of the devices. They don't see the section themselves.

If a user finds a device that they don't know, they should change their password, which also logs out the other devices.

Halogen dispatches `OtherDevicesLoggedOut` when a user presses the button. It is in the `halogen` package.

### Hiding the devices

If several people share an account, each of them would see the others' addresses and could log them out. You may leave the section out using `WithoutDevices`:

```go title="admin/panel.go"
Profile(ProfilePage()).
WithoutDevices()
```

## Asking for the current password

You may ask for the password before some fields of your form change, such as the email address. Add a password field and call `CurrentPassword` on it. Halogen then compares what the user types with their password:

```go title="admin/profile.go" preview="A profile form with Name holding Olivia Martin, Email holding admin@example.com and an empty Current password field with the hint Required to change your email"
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Profile holds the changes a team member submits.
type Profile struct {
	Name            string  `json:"name"`
	Email           string  `json:"email"`
	CurrentPassword *string `json:"current_password"`
}

// ProfilePage lets a team member edit their name and request an email change.
func ProfilePage() *halogen.Page[Profile, models.User] {
	return halogen.NewPage[Profile]("Profile", policies.ViewPanel).
		Form(func(p *Profile) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewTextInput(&p.Email).Email().Required().MaxLength(255),
				form.NewTextInput(&p.CurrentPassword).Label("Current password").Password().CurrentPassword().
					Hint("Required to change your email"),
			)
		}).
		MountFunc(func(_ context.Context, user *models.User) (*Profile, error) {
			return &Profile{Name: user.Name, Email: user.Email}, nil
		}).
		SubmitFunc(saveProfile)
}

func saveProfile(ctx context.Context, user *models.User, profile Profile) (*halogen.Notification, error) {
	if profile.Email != user.Email {
		if err := accounts.RequirePasswordConfirmation(ctx); err != nil {
			return nil, err
		}
		taken, err := model.Query[models.User]().WhereEq("email", profile.Email).Exists(ctx)
		if err != nil {
			return nil, err
		}
		if taken {
			return nil, &web.InputError{Fields: validation.Errors{
				{Field: "email", Messages: []string{"This address is already in use."}},
			}}
		}
		if err := accounts.RequestEmailChange(ctx, user, profile.Email); err != nil {
			return nil, err
		}
	}
	if err := model.Update(ctx, user, db.Values{"name": profile.Name}); err != nil {
		return nil, err
	}
	return halogen.NewNotification("Profile saved.").Status(schema.StatusSuccess), nil
}

```

A user who only edits their name can leave the field empty. When the address changes, `accounts.RequirePasswordConfirmation` asks for the password. These checks share the five tries a minute with the password section.

Someone without a password doesn't see this field, and neither does anyone if the panel is [without a password login](login.md#logging-in-without-a-password). They [confirm it's them](#what-counts-as-a-confirmation) in another way: Halogen sends them to `/admin/confirm-password`, which leads back to the form.

## Email changes

The sample above doesn't save the address at once. It calls `accounts.RequestEmailChange`, and the user keeps their old address until they prove that the other one is theirs. Turn this on using `EmailChangeVerification`:

```go title="admin/panel.go"
EmailChangeVerification().
Profile(ProfilePage())
```

Halogen sends two emails from the queue, so [run a worker](../production/queues-and-files.md):

- The address that the user asked for gets a link that confirms the change. It works for one hour, and only for the user who asked.
- The old address gets a link that cancels the change, or undoes it. It works for 24 hours, without logging in. If someone else asked for the change, the owner of the account can take the old address back.

A user may ask for two changes a minute. The links may be opened six times a minute for one user, and six times from one network. Once the user has confirmed it's them, check that nobody else has the address, as the sample does. Keep a unique index on the column.

The request needs the password that the user has just typed in the form, as in the sample, or a [recent confirmation](#password-confirmation).

Your user model saves the address. Implement `accounts.HasEmailChangeVerification` with a `ChangeEmail` method, which Halogen calls when either link changes the address:

```go title="models/accounts.go"
import (
	"context"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"
)

// ChangeEmail saves the address and its verification time together.
func (u *User) ChangeEmail(ctx context.Context, email string) error {
	return model.Update(ctx, u, db.Values{"email": email, "email_verified_at": date.Now(ctx)})
}

```

The model must also [say who is verified](registration.md#preparing-the-user) and have a [mail address](password-reset.md#telling-halogen-where-to-send-the-link).

:::warning
Save the verification time together with the address. If you ever change an address without this flow, empty `email_verified_at` in the same write. Otherwise the user counts as verified for an address that nobody checked.
:::

If the panel uses [email verification](registration.md#email-verification) and you save an unverified address yourself, the user gets a verification link right away.

### Testing an email change

Your test may open both links. This one checks that the address changes only after the link is opened:

```go title="admin/profile_test.go"
import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/eventtest"
	"go.laravel.com/laraveltest"
	"go.laravel.com/mailtest"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/halogentest"

	"shop/tests"
)

func profileClient(t *testing.T) *laraveltest.Client {
	t.Helper()
	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{Panel()}
	}))
}

func TestVerifyAndRevertEmail(t *testing.T) {
	client := profileClient(t)
	emails := mailtest.New(client)
	events := eventtest.New(client)
	const old, next = "admin@example.com", "olivia@shop.test"
	const page = "/admin/profile"
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.PostJSON("/admin/login", map[string]string{
		"email": old, "password": "password",
	}).AssertRedirect("/admin")
	browser.From(page).PatchJSON(page, map[string]string{
		"name": "Olivia Martin", "email": next, "current_password": "password",
	}).AssertRedirect(page)

	verify, revert := halogentest.EmailChangeLinks(t, emails, old, next)
	browser.Get(page).AssertOK().AssertProp("record.email", old)
	browser.Get(verify).AssertRedirect("/admin")
	browser.Get(page).AssertOK().AssertProp("record.email", next)
	halogentest.AssertSecurityEvent(t, events, func(e accounts.EmailChanged) bool {
		return e.Actor == "1"
	})

	client.Client.NewBrowser().WithoutRedirects().Get(revert).AssertRedirect("/admin/login")
	browser.Get(page).AssertOK().AssertProp("record.email", old)
	halogentest.AssertSecurityEvent(t, events, func(e accounts.EmailChangeReverted) bool {
		return e.Actor == "1"
	})
}

```

Halogen dispatches `EmailChangeRequested`, `EmailChanged` and `EmailChangeReverted`. They are in the `accounts` package.

## Asking for the password before an action

Before something that can't be undone, you may want to be sure who is at the computer. `RequiresConfirmation` only asks whether to go on. To make the user prove who they are, call `RequiresPasswordConfirmation`:

```go title="admin/cancel_order.go" preview="A Cancel order confirmation for order 10265, saying The order will be marked as cancelled, with Cancel and red Cancel order buttons."
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// CancelOrder closes an order before it ships.
type CancelOrder struct{}

// Definition asks for consent and a recent identity check.
func (CancelOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Icon(schema.IconCircleX).Color(schema.ColorDanger).
		RequiresConfirmation().ModalDescription("The order will be marked as cancelled.").
		RequiresPasswordConfirmation()
}

// Authorize reserves cancellation for admins working on open orders.
func (CancelOrder) Authorize(_ context.Context, user *models.User, order *models.Order) error {
	if user.Role != models.RoleAdmin || !order.Status.IsOpen() {
		return auth.Deny("Only an admin cancels an open order.")
	}
	return nil
}

// Handle records the cancellation.
func (CancelOrder) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := model.Update(ctx, order, db.Values{"status": models.OrderStatusCancelled}); err != nil {
		return nil, err
	}
	return action.Success("Order #" + order.Number + " cancelled."), nil
}

```

When the user presses **Cancel order**, a dialog asks for their password where they are. A right password closes the dialog and runs the action, with what they typed in its form and the records they selected. A wrong one shows its error in the dialog. If they close the dialog, the action doesn't run and its form stays as it was.

The server checks the confirmation again on every run, after the action's policy. If the confirmation ran out before the action arrived, it sends the user to the page at `/admin/confirm-password`, which leads back to the action. A store with [its own domain](tenant-domains-and-billing.md#domains) always uses this page. Changing a second factor, [connecting an AI client](../ai-and-api/oauth.md) and an action in a [notification](../panels/notifications.md) use this page too. A JSON request gets a `423`.

To protect your own code, call `accounts.RequirePasswordConfirmation` and return its error. The user goes to the same page:

```go title="handlers/cancel_order.go"
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/accounts"

	"shop/models"
)

func cancelOrder(ctx context.Context, order *models.Order) error {
	if err := accounts.RequirePasswordConfirmation(ctx); err != nil {
		return err
	}

	return model.Update(ctx, order, db.Values{"status": models.OrderStatusCancelled})
}

```

Outside a panel, the answer is a `423`.

### What counts as a confirmation

Halogen asks each user for the strongest proof they have:

- A user with a [second factor](multi-factor-authentication.md) uses it.
- A user without one enters their password.
- A user with neither, such as one who came through [social login](social-login.md), needs a recent login. So does everyone without a second factor if the panel is [without a password login](login.md#logging-in-without-a-password).

"Remember me" doesn't count as a login here. Neither does [impersonating](impersonation.md) the user.

A user may try five times a minute from one network, and 20 times in ten minutes from all networks together. A right answer clears both counts. Wrong answers also count for the network as a whole. This count is separate from its [failed logins](login.md#limit-failed-logins), but has the same limit.

### Changing how long it lasts

By default, a confirmation lasts three hours in the same session. You may change that using `PasswordConfirmation` on the panel. Here it lasts 15 minutes:

```go title="admin/panel.go"
PasswordConfirmation(15 * time.Minute)
```

The shortest time is one second. With less, your application doesn't start.

### Testing a confirmation

Halogen dispatches `PasswordConfirmed` and `PasswordConfirmationFailed` from the `accounts` package. This test confirms a password and looks for the event:

```go title="admin/password_test.go"
import (
	"testing"

	"go.laravel.com/eventtest"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestConfirmPassword(t *testing.T) {
	client := tests.New(t)
	events := eventtest.New(client)
	user := client.Create(factories.User)
	browser := client.ActingAs(&user).Client
	halogentest.ConfirmPassword(browser, "/admin", "wrong").AssertUnprocessable().AssertInvalid("password")
	halogentest.AssertSecurityEvent(t, events, func(e accounts.PasswordConfirmationFailed) bool {
		return e.Actor == user.AuthIdentifier()
	})
	halogentest.ConfirmPassword(browser, "/admin", "password").AssertCreated()
	halogentest.AssertSecurityEvent(t, events, func(e accounts.PasswordConfirmed) bool {
		return e.Actor == user.AuthIdentifier()
	})
}

```

## Deleting the account

You may let users delete their own account from their profile using `AccountDeletion`:

```go title="admin/panel.go"
Profile(ProfilePage()).
AccountDeletion()
```

The profile then has a "Delete account" section. Before it deletes anything, Halogen asks "Delete your account?" and for a [confirmation of who they are](#what-counts-as-a-confirmation). Afterwards the user is logged out and returns to the login page.

The panel needs a profile for this. Without one, your application doesn't start.

:::warning
Deleting a user also deletes every record whose foreign key cascades. Check your own tables before you turn this on.
:::

Halogen [erases the user from its own tables](../production/personal-data.md#removing-a-user): it deletes what is theirs, such as their notifications and access tokens, empties their messages in the discussions, and takes their ID out of the activity log.

If a foreign key refuses the deletion, the account stays and the user reads that it is still in use.

### Choosing who may delete their account

Use `AccountDeletionFor` instead to let a policy decide. In this store the staff may leave, but an admin has to ask another admin:

```go title="admin/panel.go"
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ability"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// DeleteOwnAccount lets the staff leave on their own: an admin's account
// closes once another admin takes the catalog over.
var DeleteOwnAccount = ability.New("AccountPolicy", "delete_own_account", func(_ context.Context, user *models.User) error {
	if user.Role == models.RoleAdmin {
		return auth.Deny("Ask another admin to close your account.")
	}

	return nil
})

// Panel lets the team delete their accounts from their profile. The orders
// that a member took by phone stay, and the taker's foreign key empties with
// the user's row.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		Profile(ProfilePage()).
		AccountDeletionFor(DeleteOwnAccount)
}

```

A user who may not delete their account sees your reason in place of the button. If they send the request anyway, they get a `403`. So does anyone who is impersonating another user.

### Cleaning up first

You may want to keep what the user worked on. Pass a function to `OnAccountDeletion`, which runs before Halogen deletes the user. The panel still needs `AccountDeletion` or `AccountDeletionFor`. This one hands the user's orders to another admin:

```go title="admin/panel.go"
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel hands the orders of a member who deletes their account to another
// admin.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Profile(ProfilePage()).
		AccountDeletion().
		OnAccountDeletion(handOverOrders)
}

func handOverOrders(ctx context.Context, user *models.User) error {
	admin, err := model.Query[models.User]().
		WhereEq("role", models.RoleAdmin).
		Where("id", "!=", user.ID).
		First(ctx)
	if err != nil {
		return err
	}
	_, err = model.Query[models.Order]().
		WhereEq("user_id", user.ID).
		Update(ctx, db.Values{"user_id": admin.ID})

	return err
}

```

Everything runs in one database transaction. If your code returns an error, the account stays and so do the orders. That also happens here when there is no other admin.

Halogen dispatches `accounts.AccountDeleted` in the same transaction.

## Available methods

These are the methods of the panel:

| Option | Method | Does |
|---|---|---|
| Profile page | `Profile` | Choose the page where users edit their account. |
| Email change | `EmailChangeVerification` | Keep the old address until the other one is confirmed. |
| Confirmation time | `PasswordConfirmation` | Set how long a confirmation lasts. |
| Devices | `WithoutDevices` | Leave out the devices that the user is logged in on. |
| Account deletion | `AccountDeletion`, `AccountDeletionFor` | Let users delete their account, or let a policy decide. |
| Cleanup | `OnAccountDeletion` | Run your code before the user is deleted. |

You use these on the form, on an action, on your user model or in your own code:

| Option | Method | Does |
|---|---|---|
| Password field | `CurrentPassword` | Compare a field with the user's password. |

| Address request | `accounts.RequestEmailChange` | Send the two links. |
| Address change | `ChangeEmail` | Save the confirmed address. |
| Action | `RequiresPasswordConfirmation` | Ask for the password before an action. |
| Own code | `accounts.RequirePasswordConfirmation` | Ask for the password in a page or a handler. |
| Access tokens | `form.NewAIAccess` | List the user's tokens and AI clients. |
