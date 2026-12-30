# Password Reset

Email a link to someone who forgot their password, and change the two pages that lead to a new one.

## Introduction

If someone forgets their password, you may let them choose another one. Call the `PasswordReset` method on your panel:

```go title="admin/panel.go" preview="A form with one Email address field, which asks for a password reset link."
PasswordReset()
```

The login page then shows a "Forgot password?" link, which opens this form at `/admin/forgot-password`. The user enters their email address and gets a link to a page where they set a new password.

They always enter their email address here, even if they [log in with a username](login.md#logging-in-with-a-username).

Links open the route named `password.reset`, and an application has only one. If you have several panels, call `PasswordReset` on one of them.

## Telling Halogen where to send the link

Halogen emails the user, so it needs their address. Give your user model a `MailAddress` method, which makes it a `mail.Recipient`:

```go title="models/user.go"

// MailAddress is where the panel mails the member, such as a password reset
// or a verification link.
func (u User) MailAddress() mail.Address {
	return mail.Address{Name: u.Name, Email: u.Email}
}

```

The email is queued. Set up your application's mail and [run a queue worker](../production/queues-and-files.md), or nothing arrives.

If you load users with a provider of your own, implement `FindByEmail` on it, so that Halogen can find them by email address.

## What the user sees

After a valid address, the form gives way to this answer: "If sam@example.com has an account, a reset link is on its way", with the address they entered. The answer is the same if no account has the address, or if your [access rule](index.md#panel-access) refuses the user. It also takes at least [the time you set for logins](login.md#make-every-attempt-take-as-long). The user may then send the link again, or enter another address.

The link works once, for 60 minutes. After that, the page offers to send another one. A user gets at most one email a minute, and each link replaces the one before it.

When the password is saved, the user is logged out everywhere else and returns to the login page.

Both forms have a limit. One network may send each of them twice a minute, and the second form may only be sent twice a minute for one address.

### Access tokens and connected apps

A reset also ends the user's [access tokens](../ai-and-api/access-tokens.md) and disconnects their [connected apps](../ai-and-api/oauth.md). This covers every panel with the same user type, not only the one with the reset page. A script or an app is refused at its next call, and it can't renew its access.

Why? People often reset a password because someone else got into their account. That person may have created a token of their own, which would keep working after the password changed.

If anything ended, the login page tells the user: "Your access tokens and connected apps have stopped working. Set up again the ones you still need." The [activity log](../resources/activity-log.md#changes-to-an-account) has an entry for each one.

[Changing the password](profile.md#changing-the-password) on the profile keeps them, because the user has just typed their old password.

:::warning
Halogen only does this for a reset on the panel's own page. If your application has another reset page, or lets an admin set a colleague's password, [revoke the tokens in your code](../ai-and-api/access-tokens.md#revoking-tokens-in-code).
:::

If a script must keep working whatever happens to a colleague's password, create its token as a user made for that script.

## Changing the forms

You may replace both pages, the same way you [change the login form](login.md#changing-the-login-form). Create the first one with `accounts.NewRequestPasswordReset`. Its `Form` method receives the email field as `accounts.RequestPasswordResetFields`:

```go title="admin/forgot_password.go" preview="An information notice headed Use your work address, saying The link goes to the address you log in with, above the Email address field."
import (
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
)

// ForgotPassword returns the page that asks for a reset link.
func ForgotPassword() *accounts.Page[struct{}, accounts.RequestPasswordResetFields] {
	return accounts.NewRequestPasswordReset[struct{}]().Form(forgotPasswordForm)
}

func forgotPasswordForm(_ *struct{}, fields accounts.RequestPasswordResetFields) *form.Form {
	return form.New(
		form.NewCallout("Use your work address").
			Description("The link goes to the address you log in with.").
			Status(schema.StatusInfo),
		fields.Email,
	)
}

```

Create the second one with `accounts.NewResetPassword`. Its `accounts.ResetPasswordFields` hold the email address, the password and its confirmation:

```go title="admin/new_password.go" preview="A form with a read-only Email address, a New password field with the line Choose a strong password under it, and a Confirm password field."
import (
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/form"
)

// NewPassword returns the page that sets a new password.
func NewPassword() *accounts.Page[struct{}, accounts.ResetPasswordFields] {
	return accounts.NewResetPassword[struct{}]().Form(newPasswordForm)
}

func newPasswordForm(_ *struct{}, fields accounts.ResetPasswordFields) *form.Form {
	return form.New(
		fields.Email,
		fields.Password.HelperText("Choose a strong password."),
		fields.PasswordConfirmation,
	)
}

```

The address comes from the link, so the user can't change it.

Then pass both pages to `PasswordResetPages`. It turns password reset on, so you don't need `PasswordReset` as well:

```go title="admin/panel.go"
PasswordResetPages(ForgotPassword(), NewPassword())
```

Keep the email field on the first page, and both password fields on the second. Without them, your application doesn't start.

### Checking the request first

Each page may refuse a request, as a [login page](login.md#checking-the-request-first) can. Use `AuthenticateFunc`. This store only sends links to people in its office:

```go title="admin/forgot_password.go"
import (
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/accounts"
)

// The office's address.
const office = "203.0.113.10"

// ForgotPassword returns the page that asks for a reset link, which takes
// requests from the office alone.
func ForgotPassword() *accounts.Page[struct{}, accounts.RequestPasswordResetFields] {
	return accounts.NewRequestPasswordReset[struct{}]().AuthenticateFunc(fromOffice)
}

func fromOffice(r *web.Request, _ struct{}) error {
	if r.IP() == office {
		return nil
	}

	return &web.InputError{Fields: validation.Errors{
		{Field: "email", Messages: []string{"Ask for a link from the office."}},
	}}
}

```

On the first page, the check runs before Halogen looks for the account. On the second, it runs before Halogen checks the link.

Each page may also have [fields of its own](login.md#asking-for-something-else), whose type you name in the brackets, as in `accounts.NewResetPassword[Captcha]()`. The check receives their values. Don't name one `email`, or on the second page `password`, `password_confirmation` or `token`, because the panel uses these names.

## Listening for resets

Halogen dispatches two events, which are in the `halogen` package:

- `PasswordResetRequested` each time Halogen accepts a request for a link, for an unknown address too. This helps you notice someone trying many of them. It isn't dispatched for an invalid form, a request that your own check refuses, or one over the limit.
- `PasswordReset` once a password is saved.

## Available methods

These are the methods of the panel:

| Option | Method | Does |
|---|---|---|
| Password reset | `PasswordReset` | Add the two pages and the link on the login page. |
| Pages of your own | `PasswordResetPages` | Use your own forms. |

A page of your own has these:

| Option | Method | Does |
|---|---|---|
| First page | `accounts.NewRequestPasswordReset` | Declare the page that asks for a link. |
| Second page | `accounts.NewResetPassword` | Declare the page that sets the password. |
| Extra fields | The type of the page | Declare fields of your own. |
| Form | `Form` | Arrange the fields. |
| Check | `AuthenticateFunc` | Refuse a request first. |
