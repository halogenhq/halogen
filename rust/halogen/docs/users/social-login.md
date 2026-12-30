# Social Login

Add GitHub, Google, Microsoft or another provider to your login page, and decide which user each account belongs to.

## Introduction

If your team already has accounts with GitHub, Google or Microsoft, you may let them log in with those. Pass the providers to the `social_login` method of your panel:

```rs title="src/admin/mod.rs"
.social_login([Provider::github(), Provider::google()])
```

The [login page](login.md) then shows a button for each one, such as "Continue with GitHub". It must be the panel's own login page, so you can't combine social login with `without_login`.

Laravel comes with three providers: `Provider::github`, `Provider::google` and `Provider::microsoft`. You may also [add another one](#adding-another-provider).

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

A button only shows once you set the client ID and the secret of its provider. You may leave them out on your own machine.

Halogen builds the callback URL itself, so `GITHUB_REDIRECT_URI` stays free for the rest of your application. If you have several panels, register the URL of each one with the provider.

## Finding the user

Halogen never creates an account from a social login. Your user model says which user the account belongs to. Implement `HasSocialLogin` with a `find_for_social_login` method:

```rs title="src/models/user.rs"
use halogen::accounts::HasSocialLogin;
use laravel::auth::social;
use laravel::model::update;

impl HasSocialLogin for User {
    async fn find_for_social_login(
        profile: &social::User,
    ) -> laravel::Result<Option<Self>> {
        let Some(email) = profile.verified_email() else {
            return Ok(None);
        };
        let Some(mut user) = User::first_where(User::email.eq(email)).await? else {
            return Ok(None);
        };
        if user.email_verified_at.is_none() {
            update!(user {
                password: None,
                email_verified_at: laravel::now()
            })
            .await?;
        }
        Ok(Some(user))
    }
}
```

The provider proves that the address belongs to the user. If your own application never verified it, the sample marks it as verified and removes the old password, so the `password` column may be empty.

If nobody matches, return `Ok(None)`. The user goes back to the login page and reads "No account uses this login. Try another way to log in." Return an error only if the search itself failed.

:::warning
Only match an address that the provider has verified, using `verified_email()`. An unverified address may belong to someone else. The safest choice is to store the provider's name and its user ID on your user, and match those.
:::

The provider may send more than the address, such as the groups of the user. You find everything it sent in `profile.raw`. [Company Login](company-login.md#giving-each-group-a-role) uses it to give each group a role.

The rest works like any other login. Your [access rule](index.md#panel-access) and [second factors](multi-factor-authentication.md) apply, and refused logins count toward the [same limits](login.md#limit-failed-logins). They count for the account at the provider, such as `github:1234`, in place of a login name.

## Changing a button

By default, a button shows the name of its provider and no icon. You may change the name using `label` and add an icon using `icon`. To ask the provider for more than it shares by default, use `scopes`:

```rs title="src/admin/mod.rs"
.social_login([
    Provider::microsoft()
        .label("Shop account")
        .icon(Icon::KeyRound),
    Provider::new("gitlab")
        .label("GitLab")
        .scopes(["read_user"]),
])
```

These scopes are added to the ones that Laravel already asks for.

## Adding another provider

You may use a provider that isn't built into Laravel, such as GitLab in the sample above. Register it with `app.social().extend("gitlab", ..)`, as the [Laravel docs](https://laravel.com/rust/docs/0.x/social-login) explain, and pass the same name to `Provider::new`. Its keys are `GITLAB_CLIENT_ID` and `GITLAB_CLIENT_SECRET`.

If you need the name of a provider in your own code, call `name()` on it. `Provider::github().name()` returns `github`.

If you don't set a label, the button shows the provider's name as you wrote it.

Name each provider once. Your application doesn't start with the same one twice, or with an empty list.

## Available methods

| Option | Method | Does |
|---|---|---|
| Providers | `social_login` | Add the buttons to the login page. |
| Built-in provider | `Provider::github`, `Provider::google`, `Provider::microsoft` | Use a provider that Laravel knows. |
| Other provider | `Provider::new` | Use a provider that you registered. |
| Label | `label` | Name the provider on its button. |
| Icon | `icon` | Add an icon to the button. |
| Scopes | `scopes` | Ask the provider for more. |
| Provider name | `name` | Read the name of a provider. |
| Sent data | `profile.raw` | Read everything that the provider sent. |
| Matching user | `find_for_social_login` | Find the user of an account. |
