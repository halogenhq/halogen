# Social Login

Add GitHub, Google, Microsoft or another provider to your login page, and decide which user each account belongs to.

## Introduction

If your team already has accounts with GitHub, Google or Microsoft, you may let them log in with those. Pass the providers to the `SocialLogin` method of your panel:

```go title="admin/panel.go"
SocialLogin(accounts.NewProvider(social.GitHub), accounts.NewProvider(social.Google))
```

The [login page](login.md) then shows a button for each one, such as "Continue with GitHub". It must be the panel's own login page, so you can't combine social login with `WithoutLogin`.

Laravel comes with three providers, which you pass to `accounts.NewProvider`: `social.GitHub`, `social.Google` and `social.Microsoft`. You may also [add another one](#adding-another-provider).

Two things are left to do: register your application with the provider, and tell Halogen which user an account belongs to.

## Registering your application

The provider asks for the address that users return to, often called the callback URL. The name of the provider is part of it. For GitHub, a panel at `/admin` uses this one:

```text
https://shop.example.com/admin/auth/github/callback
```

The provider then gives you a client ID and a secret. Put them in your `.env` file:

```dotenv
GITHUB_CLIENT_ID=
GITHUB_CLIENT_SECRET=
```

For Google and Microsoft, the names begin with `GOOGLE_` and `MICROSOFT_`.

The buttons of these three only show once you set the client ID and the secret. You may leave them out on your own machine.

Halogen builds the callback URL itself, so `GITHUB_REDIRECT_URI` stays free for the rest of your application. If you have several panels, register the URL of each one with the provider.

## Finding the user

Halogen never creates an account from a social login. Your user model says which user the account belongs to. Implement `accounts.HasSocialLogin` with a `FindForSocialLogin` method:

```go title="models/user.go"

// FindForSocialLogin finds the member whose address is the provider's
// verified address, or none.
func (User) FindForSocialLogin(ctx context.Context, profile *social.Profile) (*User, error) {
	email := profile.VerifiedEmail()
	if email == "" {
		return nil, nil
	}
	found, err := model.Query[User]().WhereEq("email", email).First(ctx)
	user, err := auth.Found(&found, err)
	if err != nil || user == nil || user.EmailVerifiedAt != nil {
		return user, err
	}

	return user, model.Update(ctx, user, db.Values{
		"password":          nil,
		"email_verified_at": date.Now(ctx),
	})
}

```

The provider proves that the address belongs to the user. If your own application never verified it, the sample marks it as verified and removes the old password, so the `password` column may be empty.

If nobody matches, return `nil, nil`. The user goes back to the login page and reads "No account uses this login. Try another way to log in." Return an error only if the search itself failed.

:::warning
Only match an address that the provider has verified, using `VerifiedEmail()`. An unverified address may belong to someone else. The safest choice is to store the provider's name and its user ID on your user, and match those.
:::

The provider may send more than the address, such as the groups of the user. You find everything it sent in `profile.Raw`. [Company Login](company-login.md#giving-each-group-a-role) uses it to give each group a role.

The rest works like any other login. Your [access rule](index.md#panel-access) and [second factors](multi-factor-authentication.md) apply, and refused logins count toward the [same limits](login.md#limit-failed-logins). They count for the account at the provider, such as `github:1234`, in place of a login name.

## Changing a button

By default, a button shows the name of its provider and no icon. You may change the name using `Label` and add an icon using `Icon`. To ask the provider for more than it shares by default, use `Scopes`:

```go title="admin/panel.go"
SocialLogin(
	accounts.NewProvider(social.Microsoft).Label("Shop account").Icon(schema.IconKeyRound),
	accounts.NewProvider("gitlab").Label("GitLab").Scopes("read_user"),
)
```

These scopes are added to the ones that Laravel already asks for.

## Adding another provider

You may use a provider that isn't built into Laravel, such as GitLab in the sample above. Register it with `app.SocialProvider`, as the [Laravel docs](https://laravel.com/go/docs/0.x/social-login) explain, and pass the same name to `accounts.NewProvider`. Its keys are `GITLAB_CLIENT_ID` and `GITLAB_CLIENT_SECRET`, and Halogen fills in the callback URL. For a name such as `my-company`, the variables start with `MY_COMPANY_`.

If your application keeps the keys somewhere else, give them to `app.SocialProvider`. Then set its `RedirectURI` to the panel's callback URL too. The button of such a provider always shows, also without keys.

If you don't set a label, the button shows the provider's name as you wrote it.

Name each provider once, in small letters with hyphens, such as `my-company`. Your application doesn't start with another kind of name, with the same one twice, or with an empty list.

## Available methods

| Option | Method | Does |
|---|---|---|
| Providers | `SocialLogin` | Add the buttons to the login page. |
| Built-in provider | `accounts.NewProvider` | Use a provider that Laravel knows. |
| Other provider | `accounts.NewProvider` | Use a provider that you registered. |
| Label | `Label` | Name the provider on its button. |
| Icon | `Icon` | Add an icon to the button. |
| Scopes | `Scopes` | Ask the provider for more. |

| Sent data | `profile.Raw` | Read everything that the provider sent. |
| Matching user | `FindForSocialLogin` | Find the user of an account. |
