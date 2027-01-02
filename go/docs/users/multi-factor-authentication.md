# Multi-Factor Authentication

Ask your team for a second step at login, with an authenticator app, a code by email, a passkey or a provider of your own.

## Introduction

A password may leak. With multi-factor authentication (MFA or 2FA), logging in also takes something that only the user has, such as their phone.

You offer it by passing the factors to your panel's `MultiFactorAuthentication` method. In this example, the `App` method lets each user turn on an authenticator app:

```go title="admin/panel.go"
Profile(admin.ProfilePage()).
MultiFactorAuthentication(accounts.NewMultiFactorAuthentication().
	App(accounts.NewAppAuthentication()))
```

Users turn a factor on from a section of their [profile](profile.md). A panel without a profile page can't offer one, so it fails to boot. It also does if you offer no factor, or two with the same ID.

You may choose between three built-in factors, and offer more than one:

- **Authenticator app**: a code from an app on the user's phone.
- **Email code**: a code that the panel mails when it asks for it.
- **Passkey**: a fingerprint, a face or a security key.

## Preparing the user model

Halogen saves each user's factors in columns of your users table. Add the columns in a migration, for the factors that you offer:

```go title="database/migrations/second_factors.go"
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

// The secret and the recovery codes' hashes are encrypted.
var secondFactors = db.Migration{Name: "2026_12_10_015000_add_second_factors_to_users_table", Run: addSecondFactorsToUsersTable}

func addSecondFactorsToUsersTable(ctx context.Context) error {
	return schema.Alter(ctx, "users", func(table *schema.Blueprint) {
		table.Text("app_authentication_secret").Nullable()
		table.BigInteger("app_authentication_last_step").Nullable()
		table.Text("app_authentication_recovery_codes").Nullable()
		table.Boolean("has_email_authentication").Default(false)
		table.JSON("passkeys").Nullable()
	})
}

```

Next, add the same columns to your user model:

```go title="models/user.go"

// User is a member of the shop's team.
type User struct {
	model.Model

	ID              int64      `json:"id"`
	Name            string     `json:"name"`
	Email           string     `json:"email"`
	EmailVerifiedAt *time.Time `json:"email_verified_at"`
	Password        string     `json:"-"`
	Role            Role       `json:"role"`
	// Locale is the language the panel speaks to them, a BCP 47 tag such as
	// es, or nil for the panel's.
	Locale *string `json:"locale"`
	// Timezone is the IANA time zone they work in, such as Europe/Madrid, or
	// nil for the panel's.
	Timezone      *string `json:"timezone"`
	RememberToken *string `json:"-"`
	// AppAuthenticationSecret is the secret of the member's authenticator
	// app, encrypted, while app authentication is on.
	AppAuthenticationSecret *crypt.Encrypted[string] `json:"-"`
	// AppAuthenticationLastStep is the last time step whose code passed, so
	// that a code passes once.
	AppAuthenticationLastStep *int64 `json:"-"`
	// AppAuthenticationRecoveryCodes are the hashes of the unused recovery
	// codes, encrypted.
	AppAuthenticationRecoveryCodes *crypt.Encrypted[[]string] `json:"-"`
	// HasEmailAuthentication is whether the panel mails the member a code as
	// they log in.
	HasEmailAuthentication bool `json:"has_email_authentication" db:",default"`
	// Passkeys are the passkeys that the member added on their profile.
	Passkeys *db.JSON[[]accounts.Passkey] `json:"-"`
	// KeyFobSerial is the number on the key fob that the member logs in with,
	// if they carry one.
	KeyFobSerial *string   `json:"-"`
	CreatedAt    time.Time `json:"created_at"`
	UpdatedAt    time.Time `json:"updated_at"`
}

```

The secret and the recovery codes are encrypted. Keep the `json:"-"` on these fields, so they never appear in a response.

## Logging in with a second factor

Once a user turns a factor on, their password alone doesn't log them in. The panel sends them to a page that asks for the second step. If they turned on several factors, they may switch between them there.

The user has ten minutes to answer, and five tries per minute across all their factors. If they are already logged in elsewhere in your application, the panel still asks for the second step.

:::note
The page is at `{panel}/multi-factor-authentication/challenge`. A JSON request gets a `403` until the user has answered.
:::

Your application may have [Laravel's own two-factor authentication](https://laravel.com/go/docs/0.x/two-factor-authentication) too. After a password, a social login or a registration, a user answers one challenge and not two:

- If they turned on a factor of the panel, the panel asks for it.
- If they only turned on Laravel's, the panel sends them to your application's challenge page.

A user who [logs in with a passkey](#sign-in-with-a-passkey) skips both. If the panel requires a factor, Laravel's doesn't count as one.

In the handler that checks the code, call `accounts.RecordLogin(r, user)` after `auth.CompleteTwoFactorChallenge(..)`. Then return `auth.RedirectIntended(..)`, which leads back to the panel. A panel that [logs out idle users](login.md#idle-timeout) or [limits how long a login lasts](login.md#login-lifetime) refuses a login that isn't recorded.

## Requiring a second factor

By default, each user decides whether to turn a factor on. If everyone must have one, use the `Required` method:

```go title="admin/panel.go"
import "halogenhq.dev/halogen/accounts"

// RequiredFactors asks every user to set up an authenticator app.
func RequiredFactors() *accounts.MultiFactorAuthentication {
	return accounts.NewMultiFactorAuthentication().
		App(accounts.NewAppAuthentication().Recoverable()).
		Required()
}

```

A user without a factor may log in, but only sees a page that asks them to set one up. The page is at `{panel}/multi-factor-authentication/set-up`. The rest of the panel opens as soon as they finish.

### Requiring it for some users

You may ask only some of your users, such as the admins, using the `RequiredFor` method. It takes a function that receives the user:

```go title="admin/panel.go"
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/accounts"

	"shop/models"
)

// AdminFactors asks the admins alone to set up an authenticator app.
func AdminFactors() *accounts.MultiFactorAuthentication {
	return accounts.NewMultiFactorAuthentication().
		App(accounts.NewAppAuthentication().Recoverable()).
		RequiredFor(requiresSecondFactor)
}

func requiresSecondFactor() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

```

Everyone else may still turn a factor on themselves.

## Using an authenticator app

The app shows a six-digit code that changes every 30 seconds. To set it up, the user scans a QR code on their profile and types the first code. In case the phone's clock is a little off, Halogen also accepts the code just before and the one just after. A code works once, and using it ends the codes before it.

### Naming your panel in the app

The app lists your panel under its brand name. You may show another name using the `BrandName` method:

```go title="admin/panel.go"
import "halogenhq.dev/halogen/accounts"

// BrandedCodes shows the panel as Shop admin in the authenticator app.
func BrandedCodes() *accounts.AppAuthentication {
	return accounts.NewAppAuthentication().BrandName("Shop admin")
}

```

### Giving recovery codes

A user who loses their phone may still log in with another factor, or with a recovery code. You may give out these codes using the `Recoverable` method. Each code works once:

```go title="admin/panel.go"
import "halogenhq.dev/halogen/accounts"

// RecoverableCodes gives each user ten recovery codes for a lost phone.
func RecoverableCodes() *accounts.AppAuthentication {
	return accounts.NewAppAuthentication().
		Recoverable().
		RecoveryCodeCount(10)
}

```

The user gets eight codes, unless you set another number using `RecoveryCodeCount`, which must be at least one. The panel shows them once, as the app is set up, with buttons to copy and download them.

A user may ask for a fresh set on their profile, and the old codes then stop working. To remove that button, use the `WithoutRecoveryCodeRegeneration` method:

```go title="admin/panel.go"
import "halogenhq.dev/halogen/accounts"

// KeptCodes gives recovery codes that the user can't replace.
func KeptCodes() *accounts.AppAuthentication {
	return accounts.NewAppAuthentication().
		Recoverable().
		WithoutRecoveryCodeRegeneration()
}

```

## Sending codes by email

To mail a six-digit code, pass an `accounts.NewEmailAuthentication` to the `Email` method. A code lasts four minutes, and you may change that using `CodeExpiry`, with at least one second:

```go title="admin/panel.go"
import (
	"time"

	"halogenhq.dev/halogen/accounts"
)

// EmailFactors mails a code that lasts ten minutes.
func EmailFactors() *accounts.MultiFactorAuthentication {
	return accounts.NewMultiFactorAuthentication().
		Email(accounts.NewEmailAuthentication().CodeExpiry(10 * time.Minute))
}

```

Halogen sends the code when the page that asks for it first opens. If the user has several factors, it waits until they choose this one. A reload doesn't send another.

Add a `MailAddress` method to your user to choose where the code goes. The mail is queued, so make sure a [queue worker](../production/queues-and-files.md) is running.

A user may ask for another code. Halogen sends at most two per minute, counting the first one. Only the last code works, and only in the browser that asked for it.

## Offering passkeys

A passkey lets the user confirm with their fingerprint, their face or a security key. You may offer it using the `Passkeys` method:

```go title="admin/panel.go"
import "halogenhq.dev/halogen/accounts"

// PasskeyFactors lets each user add passkeys.
func PasskeyFactors() *accounts.MultiFactorAuthentication {
	return accounts.NewMultiFactorAuthentication().
		Passkeys(accounts.NewPasskeyAuthentication())
}

```

Users may add several, such as one for their laptop and one for their phone, and give each a name. When the panel asks for a passkey, the user has five minutes and one try. After that, the page asks again.

Browsers only allow passkeys over HTTPS or on `localhost`. Set `APP_URL` to the address where your team opens the panel. 

:::warning
A passkey belongs to the host in `APP_URL`. If you move your panel to another host, the old passkeys stop working. The same happens if you rename the table of your users. Give your users another factor before you do either.
:::

### Logging in without a password

You may also let users log in with a passkey alone, using the panel's `PasskeyLogin` method:

```go title="admin/panel.go"
Profile(admin.ProfilePage()).
MultiFactorAuthentication(accounts.NewMultiFactorAuthentication().
	Passkeys(accounts.NewPasskeyAuthentication())).
PasskeyLogin()
```

The login page then has a **Log in with a passkey** button. The device already checks who the user is, so the panel asks for no password and no second step. The panel's [limit on failed logins](login.md#limit-failed-logins) still applies to the network.

This method needs passkeys and the panel's own login page. Password managers may find where users manage their passkeys at `/.well-known/passkey-endpoints`.

## Changing a factor

Before a user turns a factor on or off, or replaces their recovery codes, the panel asks them to [confirm who they are](profile.md). A JSON request without a recent confirmation gets a `423`.

If the panel requires a factor, a user who logged in recently may set up their first one without confirming. Recently means within the panel's [confirmation time](profile.md). If your application has its own login page, call `accounts.RecordLogin(r, user)` after you log the user in, so that this login counts too.

## Writing your own factor

If your team uses another device or service, you may write a provider for it. In this example, some of the team carry a key fob that shows a code, and a service checks it. The shop saves the fob's number on the user, in a `key_fob_serial` column:

```go title="admin/key_fobs.go"
import (
	"context"
	"net/url"

	"go.laravel.com/db"
	"go.laravel.com/httpclient"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// KeyFobs asks the staff for the code on their key fob.
type KeyFobs struct{}

// ID names the provider in URLs.
func (KeyFobs) ID() string { return "key-fob" }

// Label names the provider on the profile and in the challenge.
func (KeyFobs) Label(context.Context) string { return "Key fob" }

// IsEnabled reports whether user carries a fob.
func (KeyFobs) IsEnabled(user *models.User) bool { return user.KeyFobSerial != nil }

// Input asks for six digits.
func (KeyFobs) Input() schema.MultiFactorChallengeInput {
	return schema.MultiFactorChallengeInput{Type: schema.MultiFactorChallengeInputTypeCode, Length: new(6)}
}

// Prepare has nothing to send.
func (KeyFobs) Prepare(context.Context, accounts.Challenge[models.User]) (accounts.Prepared, error) {
	return accounts.Prepared{}, nil
}

// Verify asks the fobs' service about the code.
func (KeyFobs) Verify(ctx context.Context, challenge accounts.Challenge[models.User], answer string) (bool, error) {
	response, err := httpclient.Form(url.Values{"user": {challenge.User.Email}, "code": {answer}}).
		Post(ctx, "https://fobs.example.com/verify")
	if err != nil {
		return false, err
	}

	return response.Successful(), nil
}

// Disable revokes the user's fob and forgets its number.
func (KeyFobs) Disable(ctx context.Context, user *models.User) error {
	_, err := httpclient.Form(url.Values{"user": {user.Email}}).
		EnsureSuccessful().
		Post(ctx, "https://fobs.example.com/revoke")
	if err != nil {
		return err
	}

	return model.Update(ctx, user, db.Values{"key_fob_serial": nil})
}

// Actions adds the button that replaces a lost fob.
func (KeyFobs) Actions() []accounts.PanelAction {
	return []accounts.PanelAction{action.NewPanelAction(ReportLostFob{})}
}

```

When a user logs in, Halogen asks each provider whether they turned it on. If they turned on several, they only need to pass one. Every try counts toward the five per minute.

Here is what each method does:

| Method | Does |
|---|---|
| `ID` | Names the provider in URLs. Use a name in kebab case that no other factor has. |
| `Label` | Gives the name that the user reads. |
| `IsEnabled` | Says whether the user has turned this factor on. |
| `Input` | Asks for a code of some length, or for a passkey. |

| `Prepare` | Gets ready to ask, for example by sending a code. |
| `Verify` | Checks the answer. |
| `Disable` | Turns the factor off and removes what it saved. |
| `Actions` | Adds buttons to the user's profile. |

If your provider sends a code, return `accounts.Prepared{CodeSent: true}` from `Prepare`. The page then offers to send another. To make the user wait, return a `*rate.TooManyAttemptsError`.

:::warning
Accept each code only once. If you save a code yourself, save it under the user, the panel and the session of the `accounts.Challenge`.
:::

### Managing the factor on the profile

Your provider may add buttons to the profile, such as one to set the factor up. For this, give it an `Actions` method, which is the `accounts.MultiFactorAuthenticationProviderActions` interface. Each is a [panel action](../actions/index.md), and Halogen asks the user to confirm who they are before it runs:

```go title="admin/report_lost_fob.go"
import (
	"context"
	"net/url"

	"go.laravel.com/auth"
	"go.laravel.com/httpclient"

	"halogenhq.dev/halogen/action"

	"shop/models"
)

// ReportLostFob sends the user another fob.
type ReportLostFob struct{}

// Definition asks for confirmation.
func (ReportLostFob) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.RequiresConfirmation()
}

// Authorize shows the action to the users who carry a fob.
func (ReportLostFob) Authorize(_ context.Context, user *models.User) error {
	return auth.Allow(user.KeyFobSerial != nil)
}

// Handle asks the fobs' service for another one.
func (ReportLostFob) Handle(ctx context.Context, user *models.User, _ struct{}) (*action.Result, error) {
	_, err := httpclient.Form(url.Values{"user": {user.Email}}).
		EnsureSuccessful().
		Post(ctx, "https://fobs.example.com/replace")
	if err != nil {
		return nil, err
	}

	return action.Success("A new fob is on its way."), nil
}

```

A user only sees the actions that `Authorize` allows. This means you may show **Set up** while the factor is off, and **Turn off** while it is on. For the code itself, use a [one-time code input](../forms/text-input.md), and check it before you save.

### Adding the factor to your panel

To offer your factor with the built-in ones, use the `Provider` method:

```go title="admin/panel.go"
import "halogenhq.dev/halogen/accounts"

// Factors offers an authenticator app and the key fobs.
func Factors() *accounts.MultiFactorAuthentication {
	return accounts.NewMultiFactorAuthentication().
		App(accounts.NewAppAuthentication().Recoverable()).
		Provider(KeyFobs{})
}

```

You may also add it to the panel itself, using `MultiFactorAuthenticationProvider`. This is what a [plugin](../plugins/build-a-plugin.md) does, as it doesn't know which factors the panel offers:

```go title="admin/panel.go"
Profile(admin.ProfilePage()).
MultiFactorAuthenticationProvider(KeyFobs{})
```

## Asking for a code in your own pages

For an action of the panel, call `RequiresPasswordConfirmation` on it, as the [profile page](profile.md#password-confirmation) shows. Before the action runs, a dialog asks for the user's factor, or for their password if they have none. The user may choose another of their factors in the dialog, or use a recovery code.

In other code that runs for a page of the panel, call `accounts.RequirePasswordConfirmation(ctx)` before the sensitive part, and return its error. It asks in the same way.

## Helping a user who lost their device

If a user has no phone and no recovery codes left, an admin has to clear their factors. You may do so with a function like this one:

```go title="admin/reset_second_factors.go"
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"shop/models"
)

// ResetSecondFactors clears every second factor that member set up.
func ResetSecondFactors(ctx context.Context, member *models.User) error {
	_, err := model.Query[models.User]().WhereEq("id", member.ID).Update(ctx, db.Values{
		"app_authentication_secret":         nil,
		"app_authentication_last_step":      nil,
		"app_authentication_recovery_codes": nil,
		"has_email_authentication":          false,
		"passkeys":                          nil,
	})

	return err
}

```

Call it from a [record action](../actions/index.md) that only admins may run. If you wrote a provider, call its `Disable` method too. The user then logs in with their password alone. If the panel requires a factor, they have to set one up again before they see anything else.

## Testing the login

In a test, you may go through the whole login by reading the code from the mail. If the login isn't what you test, you may say that the user already passed it:

```go title="tests/multi_factor_authentication_test.go"
import (
	"context"
	"testing"

	"go.laravel.com/mailtest"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestAnEmailedCodeLogsTheAdminIn(t *testing.T) {
	client := tests.New(t)
	emails := mailtest.New(client)
	olivia := client.Create(factories.User, func(user *models.User) { user.HasEmailAuthentication = true })
	const challenge = "/admin/multi-factor-authentication/challenge"

	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.PostJSON("/admin/login", map[string]string{
		"email": olivia.Email, "password": "password",
	}).AssertRedirect(challenge)
	// The challenge mails the code as it opens.
	browser.Get(challenge).AssertOK()
	browser.PostJSON(challenge, map[string]string{
		"provider": "email", "code": halogentest.EmailAuthenticationCode(t, emails, &olivia),
	}).AssertRedirect("/admin")
	browser.Get("/admin/orders").AssertOK()

	// Requests sent as a user skip the login, so they say the challenge passed.
	client.WithContext(func(ctx context.Context) context.Context {
		return halogentest.WithMultiFactorChallengePassed(ctx, &olivia)
	}).Get("/admin/orders").AssertOK()
}

```

## Available methods

These belong to the panel:

| Option | Method | Does |
|---|---|---|
| Factors | `MultiFactorAuthentication` | Choose the factors to offer. |
| Passkey login | `PasskeyLogin` | Let users log in without a password. |
| One factor | `MultiFactorAuthenticationProvider` | Add a factor beside the others. |

These belong to the factors that you pass:

| Option | Method | Does |
|---|---|---|
| Authenticator app | `App` | Offer codes from an app. |
| Email | `Email` | Offer codes by email. |
| Passkeys | `Passkeys` | Offer passkeys. |
| Your own | `Provider` | Offer a factor that you wrote. |
| Required | `Required`, `RequiredFor` | Ask everyone, or some users, to have one. |
| App's name | `BrandName` | Name your panel in the app. |
| Recovery codes | `Recoverable`, `RecoveryCodeCount` | Give codes for a lost phone. |
| Fresh codes | `WithoutRecoveryCodeRegeneration` | Remove the button that replaces them. |
| Code's life | `CodeExpiry` | Choose how long an emailed code lasts. |
