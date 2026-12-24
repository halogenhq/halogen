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

Your team may already have an account with GitHub, Google or Microsoft. You may let them log in with it by passing the providers to the :rust[`social_login`]:go[`SocialLogin`]:php[`socialLogin`] method of your panel:

::include[../../rust/examples/shop/docs/users-and-access/src/social_login.rs#users-and-access/social-login/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/social-login/admin/panel.go#users-and-access/social-login/1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/social-login/1]{meta='title="app/Providers/AdminPanelProvider.php"'}

The [login page](login.md) then shows a button for each one, such as "Continue with GitHub". The button leads to `/admin/auth/github/redirect`, which sends the user to the provider. The page must be the panel's own. You can't combine social login with :rust[`without_login`]:go[`WithoutLogin`]:php[`withoutLogin`].

:rust[Laravel comes with three providers: `Provider::github`, `Provider::google` and `Provider::microsoft`.]:go[Laravel comes with three providers, which you pass to `accounts.NewProvider`: `social.GitHub`, `social.Google` and `social.Microsoft`.]:php[The buttons run on [Laravel Socialite](https://laravel.com/docs/13.x/socialite), which you install with `composer require laravel/socialite`. `SocialProvider::make` takes the name of its driver, such as `github`, `google` or `gitlab`.] You may also [add another one](#adding-another-provider).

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

:::rust
For Google and Microsoft, the names begin with `GOOGLE_` and `MICROSOFT_`.
:::

:::go
For Google and Microsoft, the names begin with `GOOGLE_` and `MICROSOFT_`.
:::

:::php
Then give each provider its keys in your configuration:

::include[../../php/examples/shop/config/services.php#users-and-access/social-login/1]{meta='title="config/services.php"'}

Socialite needs the `redirect` key, and `null` is enough for the panel.
:::

Halogen shows :rust[a provider's button]:go[the button of each of these three]:php[a provider's button] once you set its client ID and secret, so you may leave them out on your own machine.

Halogen builds the callback URL itself. If the rest of your application also uses GitHub, :rust[`GITHUB_REDIRECT_URI`]:go[`GITHUB_REDIRECT_URI`]:php[`redirect`] stays free for it. If you have several panels, register the URL of each one with the provider.

## Finding the user

Halogen never creates an account from a social login. Your user model says which user the account belongs to. :rust[Implement `HasSocialLogin` with a `find_for_social_login` method:]:go[Implement `accounts.HasSocialLogin` with a `FindForSocialLogin` method:]:php[Implement `Halogen\Accounts\HasSocialLogin`, whose `findForSocialLogin` method receives the account as a `Halogen\Accounts\SocialAccount`:]

::include[../../rust/examples/shop/docs/users-and-access/src/social_login.rs#users-and-access/social-login/3]{meta='title="src/models/user.rs"'}

::include[../../go/examples/shop/models/user.go#users-and-access/social-login/3]{meta='title="models/user.go"'}

::include[../../php/examples/shop/app/Models/User.php#users-and-access/social-login/3]{meta='title="app/Models/User.php"'}

If nobody matches, return :rust[`Ok(None)`]:go[`nil, nil`]:php[`null`]. The user returns to the login page with "No account uses this login. Try another way to log in.":rust[ Return an error only if the search itself failed.]:go[ Return an error only if the search itself failed.]

:::warning
Only match an address that the provider has verified, using :rust[`verified_email()`]:go[`VerifiedEmail()`]:php[`$account->verifiedEmail`]. With an unverified address, anyone could type a colleague's and log in as them. The safest choice is to store the provider's name and its user ID on your user, and match those.:php[ `SocialAccount` has them as `provider` and `id`.]
:::

:::php
Socialite gives a verified address for GitHub and Google. For any other provider, `verifiedEmail` is `null` unless its answer holds `email_verified` as `true`. Match the provider and the user ID there.
:::

The rest works like any other login. Your [access rule](index.md#panel-access) and [second factors](multi-factor-authentication.md) apply, and refused logins count toward the [same limits](login.md#limit-failed-logins). In place of a login name, Halogen counts the account at the provider, such as `github:1234`.

## Changing a button

By default, a button shows the name of its provider and no icon. You may change the name using :rust[`label`]:go[`Label`]:php[`label`] and add an icon using :rust[`icon`]:go[`Icon`]:php[`icon`]. If you need more than the provider shares by default, ask for it with :rust[`scopes`]:go[`Scopes`]:php[`scopes`]:

::include[../../rust/examples/shop/docs/users-and-access/src/social_login.rs#users-and-access/social-login/4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/social-login/admin/work_panel.go#users-and-access/social-login/4]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/social-login/4]{meta='title="app/Providers/AdminPanelProvider.php"'}

The scopes are added to the ones that :rust[Laravel]:go[Laravel]:php[Socialite] asks for.

## Adding another provider

:rust[GitLab, in the sample above, isn't built into Laravel. ]:go[GitLab, in the sample above, isn't built into Laravel. ]:rust[Use `Provider::new` with the name you gave it when you registered it with your application.]:go[Pass `accounts.NewProvider` the name you gave it when you registered it with your application.]:php[Socialite comes with drivers for GitLab, Bitbucket, Slack and others, and the community has [many more](https://socialiteproviders.com), such as Microsoft. Install the driver, add its keys to `config/services.php` and pass its name to `SocialProvider::make`. The driver must use OAuth 2.] Without a label, the button shows that name.

:::rust
Register the provider with `app.social().extend("gitlab", ..)`, as the [Laravel docs](https://laravel.com/rust/docs/0.x/social-login) explain. Its keys are `GITLAB_CLIENT_ID` and `GITLAB_CLIENT_SECRET`.

If you need the name of a provider in your own code, call `name()` on it. `Provider::github().name()` returns `github`.
:::

:::go
Register the provider with `app.SocialProvider`, as the [Laravel docs](https://laravel.com/go/docs/0.x/social-login) explain. Set its `RedirectURI` to the panel's callback URL, because Halogen can't fill it in for you. Its button always shows.
:::

:::php
A driver that you write yourself is registered with `Socialite::extend`, as the [Socialite docs](https://laravel.com/docs/13.x/socialite) explain.
:::

Name each provider once. Your application doesn't start with the same one twice, or with an empty list. :go[Write the name in small letters with hyphens, such as `my-company`.]:php[Write the name in small letters with hyphens, such as `my-company`.]

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Providers | `social_login` | `SocialLogin` | `socialLogin` | Add the buttons to the login page. |
| Built-in provider | `Provider::github`, `Provider::google`, `Provider::microsoft` | `accounts.NewProvider` | `SocialProvider::make` | Use a provider that Laravel knows. |
| Other provider | `Provider::new` | `accounts.NewProvider` | `SocialProvider::make` | Use a provider that you registered. |
| Label | `label` | `Label` | `label` | Name the provider on its button. |
| Icon | `icon` | `Icon` | `icon` | Add an icon to the button. |
| Scopes | `scopes` | `Scopes` | `scopes` | Ask the provider for more. |
| Provider name | `name` | None | `$provider->name` | Read the name of a provider. |
| Matching user | `find_for_social_login` | `FindForSocialLogin` | `findForSocialLogin` | Find the user of an account. |
