# Registration

Let colleagues create their own account, choose who may, and ask them to verify their email address.

## Introduction

By default, you create the accounts of your team yourself, or [invite each colleague](inviting-colleagues.md). To let colleagues sign up on their own, add a registration page to the panel. Create one with this command:

```shell
laravel make:halogen-page Register --registration
```

The page has two parts: a form, and a function that creates the user. This one accepts anyone with a work address and gives them the staff role:

```go title="admin/register.go" preview="A sign-up form with Name, Email address, Password and Confirm password fields."
import (
	"context"
	"strings"

	"go.laravel.com/hash"
	"go.laravel.com/model"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// teamDomain is the address every member of the team has.
const teamDomain = "@example.com"

// SignUp is what a new colleague enters on the sign-up page, beside the
// password and its confirmation, which the panel adds and checks.
type SignUp struct {
	Name  string `json:"name"`
	Email string `json:"email"`
}

// RegisterPage returns the sign-up page, where a new colleague creates their
// account with their work address.
func RegisterPage() *accounts.Registration[models.User] {
	return accounts.NewRegistration(registerForm, registerAccount)
}

func registerForm(p *SignUp) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required().MaxLength(255).
			Autocomplete(schema.AutocompleteName).Autofocus(),
		// One address opens one account, whatever its case.
		form.NewTextInput(&p.Email).Label("Email address").Email().Required().MaxLength(255).
			Autocomplete(schema.AutocompleteUsername).
			DehydrateStateFunc(func(state any) any {
				if email, ok := state.(string); ok {
					return strings.ToLower(email)
				}
				return state
			}).
			UniqueIn(func(u *models.User) *string { return &u.Email }),
	)
}

func registerAccount(ctx context.Context, data SignUp, password string) (*models.User, error) {
	if !strings.HasSuffix(data.Email, teamDomain) {
		return nil, &web.InputError{Fields: validation.Errors{
			{Field: "email", Messages: []string{"Sign up with your work address."}},
		}}
	}
	digest, err := hash.Make(ctx, password)
	if err != nil {
		return nil, err
	}
	user := &models.User{Name: data.Name, Email: data.Email, Password: digest, Role: models.RoleStaff}
	if err := model.Create(ctx, user); err != nil {
		return nil, err
	}

	return user, nil
}

```

Pass it to the panel's `Registration` method:

```go title="admin/panel.go"
Registration(RegisterPage()).
EmailVerification()
```

The page is at `/admin/register`, and a "Sign up" link on the login page leads there. Once the account exists, the user is logged in. In this example they then have to [verify their email address](#email-verification) before the panel opens.

If your panel uses your application's own login page, add the link there yourself.

## Building the form

Pass your form to `accounts.NewRegistration`. It must have the column your team logs in with, or your application doesn't start. Don't add the password. The panel puts it and its confirmation below your fields, and checks both.

Two accounts must not share an address. The form doesn't know your table, so tell it where to look using `UniqueIn`. Keep a unique index on the column too, in case two people sign up at the same moment.

The sample also turns the email address into lowercase before it checks and saves it, using `DehydrateStateFunc`. That way, `Ana@Example.com` and `ana@example.com` are one account. [Ignore capitals on the login page](login.md#lowercase-login) as well, so that a user can type either one.

### Asking for something else

You may add fields that aren't part of the account. Declare them in the same type as the name and the address.

Here colleagues must also accept the rules of the team, using `Accepted`. The form itself refuses an address from outside, using `EndsWith`:

```go title="admin/register.go" preview="A sign-up form with Name, Email address, a checkbox to accept the rules of the team, Password and Confirm password."
import (
	"context"
	"strings"

	"go.laravel.com/hash"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// SignUp is what the sign-up asks for beyond the password.
type SignUp struct {
	Name         string `json:"name"`
	Email        string `json:"email"`
	AcceptsRules bool   `json:"accepts_rules"`
}

// RegisterPage returns the sign-up page, which takes a work address and the
// team's rules.
func RegisterPage() *accounts.Registration[models.User] {
	return accounts.NewRegistration(registerForm, registerAccount)
}

func registerForm(p *SignUp) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required().MaxLength(255).
			Autocomplete(schema.AutocompleteName).Autofocus(),
		form.NewTextInput(&p.Email).Label("Email address").Email().Required().MaxLength(255).
			Autocomplete(schema.AutocompleteUsername).
			HelperText("Your work address, which receives the link to verify it.").
			DehydrateStateFunc(func(state any) any {
				if email, ok := state.(string); ok {
					return strings.ToLower(email)
				}
				return state
			}).
			EndsWith("@example.com").
			UniqueIn(func(u *models.User) *string { return &u.Email }),
		form.NewCheckbox(&p.AcceptsRules).
			Label("I've read the team's rules for handling customers' data").
			Accepted(),
	)
}

func registerAccount(ctx context.Context, data SignUp, password string) (*models.User, error) {
	digest, err := hash.Make(ctx, password)
	if err != nil {
		return nil, err
	}
	user := &models.User{Name: data.Name, Email: data.Email, Password: digest, Role: models.RoleStaff}
	if err := model.Create(ctx, user); err != nil {
		return nil, err
	}

	return user, nil
}

```

Your own values arrive with the others, in the type you declared. A form with mistakes shows all of them at once, also those of the password.

## Creating the user

The second argument of `accounts.NewRegistration` receives the values of the form and the password. Hash the password with `hash.Make`, and return the user you created.

Set the user's role here and not in the form, so that nobody can choose their own. If you can't accept someone, return a `*web.InputError` with a message for a field, as the first sample does.

Your [access rule](index.md#panel-access) must let the user in. Don't ask for a verified address there, or a colleague who signs up can't reach the page that verifies it.

Each panel takes two attempts a minute from one network, and two for one login. A form with mistakes counts as an attempt too.

## Inviting someone

The registration page is open to anyone who finds its address, and your code decides who gets an account. It has no invitation links. To let in one particular person, [invite them](inviting-colleagues.md) instead: an admin creates the account, and the colleague gets an email and chooses a password.

You may use both in one panel. Colleagues with a work address sign up on their own, and an admin invites a freelancer who has another address.

An invited colleague has an account already, so the registration page refuses their address as taken. They choose their password through "Forgot password?" on the login page.

## Email verification

Anyone can type an address that isn't theirs. Use `EmailVerification` to keep a user out of the panel until they open a link sent to them:

```go title="admin/panel.go"
PasswordReset().
EmailVerification()
```

This works without a registration page too. A user you created yourself then has to verify their address after their first login.

Until then, every page of the panel leads to `/admin/verify-email`. There they may ask for another link, twice a minute. A JSON request gets a `403`.

Halogen sends the link from the queue, so [run a worker](../production/queues-and-files.md) and set up the mail of your application.

### Preparing the user

The panel needs to know who has verified their address. Implement `auth.MustVerifyEmail` on your user model with these two methods:

```go title="models/user.go"

// HasVerifiedEmail reports whether the member opened the link that
// verifies their address.
func (u User) HasVerifiedEmail() bool {
	return u.EmailVerifiedAt != nil
}

// EmailForVerification returns the address that the link goes to.
func (u User) EmailForVerification() string {
	return u.Email
}

```

Give the methods a value receiver, as in the sample. The user also needs a [mail address](password-reset.md#telling-halogen-where-to-send-the-link), which the link goes to. If one of the two is missing, your application doesn't start.

### Opening the link

The link opens a page of the panel, `/admin/verify-email/verify`. It saves the time in `email_verified_at` and brings the user back to the page they first asked for. If they aren't logged in, they log in first.

The link works for 60 minutes. It only works in this panel, for the user it was sent to, while they still have that address. Any other link leads back to `/admin/verify-email`, with a message that it doesn't work. A user may open six links a minute.

If your application has a page of its own for `auth.VerifyEmail`, it keeps working for the links that your application sends. `accounts.VerificationPrompt` returns the panel's address to go back to.

To verify an address that a user changes later, see [email changes](profile.md#email-change).

## Testing registration

Send the form as a colleague would, then look at the user. This test checks that the account exists and that its address isn't verified yet:

```go title="admin/register_test.go"
import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"shop/models"
	"shop/tests"
)

func TestAColleagueSignsUpWithAnUnverifiedAddress(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{Panel()}
	}))
	client.Client.NewBrowser().WithoutRedirects().PostJSON("/admin/register", map[string]any{
		"name":                  "Ana Lima",
		"email":                 "ana@example.com",
		"password":              "correct horse battery staple",
		"password_confirmation": "correct horse battery staple",
	}).AssertRedirect("/admin/verify-email")

	ana, err := model.Query[models.User]().WhereEq("email", "ana@example.com").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	if ana.EmailVerifiedAt != nil {
		t.Fatal("the address counts as verified")
	}
}

```

Halogen dispatches `accounts.Registered` after a sign-up, beside Laravel's own `Registered` event. Listen for one of them to welcome a colleague or tell an admin.

## Available methods

These are the methods of the panel:

| Option | Method | Does |
|---|---|---|
| Registration page | `Registration` | Let people create an account. |
| Email verification | `EmailVerification` | Ask for a verified email address. |

The page uses these:

| Option | Method | Does |
|---|---|---|
| Page | `accounts.NewRegistration` | Declare the page. |
| Extra fields | The type your form edits | Name the type that holds your fields. |
| Form | The first argument | Arrange the fields. |
| Account | The second argument | Create the user. |
| Way back | `accounts.VerificationPrompt` | Return to the panel from a verification page of your own. |
