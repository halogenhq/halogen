---
title: Social Login
description: Add GitHub, Google, Microsoft or another provider to your login page, and decide which user each account belongs to.
type: how-to
related:
  - users/login
  - users/registration
  - users/multi-factor-authentication
  - reference/configuration
api:
  rust: halogen::accounts::social::Provider
  go: halogenhq.dev/halogen/accounts.NewProvider
---

## Introduction

Your team may already have an account with GitHub, Google or Microsoft. You may let them log in with it by passing the providers to the :rust[`social_login`]:go[`SocialLogin`] method of your panel:

::include[../../rust/examples/shop/docs/users-and-access/src/social_login.rs#users-and-access/social-login/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/social-login/admin/panel.go#users-and-access/social-login/1]{meta='title="admin/panel.go"'}

The [login page](login.md) then shows a button for each one, such as "Continue with GitHub". The button leads to `/admin/auth/github/redirect`, which sends the user to the provider. The page must be the panel's own. You can't combine social login with :rust[`without_login`]:go[`WithoutLogin`].

:rust[Laravel comes with three providers: `Provider::github`, `Provider::google` and `Provider::microsoft`.]:go[Laravel comes with three providers, which you pass to `accounts.NewProvider`: `social.GitHub`, `social.Google` and `social.Microsoft`.] You may also [add another one](#adding-another-provider).

You have two more things to do: register your application with the provider, and tell Halogen which user an account belongs to.

## Registering your application

The provider asks for the address that users return to, often called the callback URL. It has the name of the provider in it. For GitHub, a panel at `/admin` uses this one:

```text
https://shop.example.com/admin/auth/github/callback
```

You get a client ID and a secret in return. Put them in your `.env` file:

```dotenv
GITHUB_CLIENT_ID=
GITHUB_CLIENT_SECRET=
```

For Google and Microsoft, the names begin with `GOOGLE_` and `MICROSOFT_`. Halogen shows :rust[a provider's button]:go[the button of each of these three] once you set its client ID and secret, so you may leave them out on your own machine.

Halogen builds the callback URL itself. If the rest of your application also uses GitHub, `GITHUB_REDIRECT_URI` stays free for it. If you have several panels, register the URL of each one with the provider.

## Finding the user

Halogen never creates an account from a social login. Your user model says which user the account belongs to. :rust[Implement `HasSocialLogin` with a `find_for_social_login` method:]:go[Implement `accounts.HasSocialLogin` with a `FindForSocialLogin` method:]

::include[../../rust/examples/shop/docs/users-and-access/src/social_login.rs#users-and-access/social-login/3]{meta='title="src/models/user.rs"'}

::include[../../go/examples/shop/models/user.go#users-and-access/social-login/3]{meta='title="models/user.go"'}

If nobody matches, return :rust[`Ok(None)`]:go[`nil, nil`]. The user returns to the login page with "No account matches this login." Return an error only if the search itself failed.

:::warning
Only match an address that the provider has verified, using :rust[`verified_email()`]:go[`VerifiedEmail()`]. With an unverified address, anyone could type a colleague's and log in as them. The safest choice is to store the provider's name and its user ID on your user, and match those.
:::

The rest works like any other login. Your [access rule](index.md#panel-access) and [second factors](multi-factor-authentication.md) apply, and refused logins count toward the [same limits](login.md#limit-failed-logins). In place of a login name, Halogen counts the account at the provider, such as `github:1234`.

## Changing a button

By default, a button shows the name of its provider and no icon. You may change the name using :rust[`label`]:go[`Label`] and add an icon using :rust[`icon`]:go[`Icon`]. If you need more than the provider shares by default, ask for it with :rust[`scopes`]:go[`Scopes`]:

::include[../../rust/examples/shop/docs/users-and-access/src/social_login.rs#users-and-access/social-login/4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/social-login/admin/work_panel.go#users-and-access/social-login/4]{meta='title="admin/panel.go"'}

The scopes are added to the ones that Laravel asks for.

## Adding another provider

GitLab, in the sample above, isn't built into Laravel. :rust[Use `Provider::new` with the name you gave it when you registered it with your application.]:go[Pass `accounts.NewProvider` the name you gave it when you registered it with your application.] Without a label, the button shows that name.

:::rust
Register the provider with `app.social().extend("gitlab", ..)`, as the [Laravel docs](https://laravel.com/rust/docs/0.x/social-login) explain. Its keys are `GITLAB_CLIENT_ID` and `GITLAB_CLIENT_SECRET`.

If you need the name of a provider in your own code, call `name()` on it. `Provider::github().name()` returns `github`.
:::

:::go
Register the provider with `app.SocialProvider`, as the [Laravel docs](https://laravel.com/go/docs/0.x/social-login) explain. Set its `RedirectURI` to the panel's callback URL, because Halogen can't fill it in for you. Its button always shows.
:::

Name each provider once. Your application doesn't start with the same one twice, or with an empty list. :go[Write the name in small letters with hyphens, such as `my-company`.]

## Available methods

| Option | Rust | Go | Does |
|---|---|---|---|
| Providers | `social_login` | `SocialLogin` | Add the buttons to the login page. |
| Built-in provider | `Provider::github`, `Provider::google`, `Provider::microsoft` | `accounts.NewProvider` | Use a provider that Laravel knows. |
| Other provider | `Provider::new` | `accounts.NewProvider` | Use a provider that you registered. |
| Label | `label` | `Label` | Name the provider on its button. |
| Icon | `icon` | `Icon` | Add an icon to the button. |
| Scopes | `scopes` | `Scopes` | Ask the provider for more. |
| Provider name | `name` | None | Read the name of a provider. |
| Matching user | `find_for_social_login` | `FindForSocialLogin` | Find the user of an account. |
