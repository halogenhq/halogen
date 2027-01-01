---
title: Social Login
description: Add GitHub, Google, Microsoft or another provider to your login page, and decide which user each account belongs to.
---

## Introduction

If your team already has accounts with GitHub, Google or Microsoft, you may let them log in with those. Pass the providers to the :rust[`social_login`]:go[`SocialLogin`]:php[`socialLogin`] method of your panel:

::include[../../rust/examples/shop/docs/users-and-access/src/social_login.rs#users-and-access/social-login/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/social-login/admin/panel.go#users-and-access/social-login/1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/social-login/1]{meta='title="app/Providers/AdminPanelProvider.php"'}

The [login page](login.md) then shows a button for each one, such as "Continue with GitHub". It must be the panel's own login page, so you can't combine social login with :rust[`without_login`]:go[`WithoutLogin`]:php[`withoutLogin`].

:rust[Laravel comes with three providers: `Provider::github`, `Provider::google` and `Provider::microsoft`.]:go[Laravel comes with three providers, which you pass to `accounts.NewProvider`: `social.GitHub`, `social.Google` and `social.Microsoft`.]:php[The buttons need [Laravel Socialite](https://laravel.com/docs/13.x/socialite), which you install with `composer require laravel/socialite`. Pass the name of a Socialite driver to `SocialProvider::make`, such as `github`, `google` or `gitlab`.] You may also [add another one](#adding-another-provider).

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

:rust[A button only shows once you set the client ID and the secret of its provider.]:go[The buttons of these three only show once you set the client ID and the secret.]:php[A button only shows once you set the client ID and the secret of its provider.] You may leave them out on your own machine.

Halogen builds the callback URL itself, so :rust[`GITHUB_REDIRECT_URI`]:go[`GITHUB_REDIRECT_URI`]:php[`redirect`] stays free for the rest of your application. If you have several panels, register the URL of each one with the provider.

## Finding the user

Halogen never creates an account from a social login. Your user model says which user the account belongs to. :rust[Implement `HasSocialLogin` with a `find_for_social_login` method:]:go[Implement `accounts.HasSocialLogin` with a `FindForSocialLogin` method:]:php[Implement `Halogen\Accounts\HasSocialLogin`. Its `findForSocialLogin` method receives the account as a `Halogen\Accounts\SocialAccount`:]

::include[../../rust/examples/shop/docs/users-and-access/src/social_login.rs#users-and-access/social-login/3]{meta='title="src/models/user.rs"'}

::include[../../go/examples/shop/docs/users-and-access/social-login/models/user.go#users-and-access/social-login/3]{meta='title="models/user.go"'}

::include[../../php/examples/shop/docs/app/Users/Social/User.php#users-and-access/social-login/3]{meta='title="app/Models/User.php"'}

The provider proves that the address belongs to the user. If your own application never verified it, the sample marks it as verified and removes the old password, so the `password` column may be empty.

If nobody matches, return :rust[`Ok(None)`]:go[`nil, nil`]:php[`null`]. The user goes back to the login page and reads "No account uses this login. Try another way to log in.":rust[ Return an error only if the search itself failed.]:go[ Return an error only if the search itself failed.]

:::warning
Only match an address that the provider has verified, using :rust[`verified_email()`]:go[`VerifiedEmail()`]:php[`$account->verifiedEmail`]. An unverified address may belong to someone else. The safest choice is to store the provider's name and its user ID on your user, and match those.:php[ `SocialAccount` has them as `provider` and `id`.]
:::

:::php
For GitHub and Google, `verifiedEmail` holds the address that the provider has verified. For any other provider it is `null`, unless the provider's answer has `email_verified` set to `true`. Match the provider and the user ID there.
:::

The provider may send more than the address, such as the groups of the user. You find everything it sent in :rust[`profile.raw`]:go[`profile.Raw`]:php[`$account->raw`]. [Company Login](company-login.md#giving-each-group-a-role) uses it to give each group a role.

The rest works like any other login. Your [access rule](index.md#panel-access) and [second factors](multi-factor-authentication.md) apply, and refused logins count toward the [same limits](login.md#limit-failed-logins). They count for the account at the provider, such as `github:1234`, in place of a login name.

## Changing a button

By default, a button shows the name of its provider and no icon. You may change the name using :rust[`label`]:go[`Label`]:php[`label`] and add an icon using :rust[`icon`]:go[`Icon`]:php[`icon`]. To ask the provider for more than it shares by default, use :rust[`scopes`]:go[`Scopes`]:php[`scopes`]:

::include[../../rust/examples/shop/docs/users-and-access/src/social_login.rs#users-and-access/social-login/4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/social-login/admin/work_panel.go#users-and-access/social-login/4]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/social-login/4]{meta='title="app/Providers/AdminPanelProvider.php"'}

These scopes are added to the ones that :rust[Laravel]:go[Laravel]:php[Socialite] already asks for.

## Choosing an account

Someone may have two accounts at a provider, such as a private one and one for work. The provider may then log them in with the account that the browser used last, without asking. To let them choose each time, send the provider a `prompt` using the :rust[`with`]:go[`Params`]:php[`with`] method:

::include[../../rust/examples/shop/docs/users-and-access/src/social_login.rs#users-and-access/social-login/parameters]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/social-login/admin/account_panel.go#users-and-access/social-login/parameters]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/social-login/parameters]{meta='title="app/Providers/AdminPanelProvider.php"'}

You may send any parameter that your provider describes in its docs. These are useful for a panel:

| Parameter | Providers | Does |
|---|---|---|
| `prompt=select_account` | GitHub, Google, Microsoft | Lets the user choose an account. |
| `prompt=login` | Microsoft, Okta | Asks the user to log in again, even if the provider still knows them. |
| `hd=example.com` | Google | Offers the accounts of your company's domain. |

:::warning
A user can change what the browser sends. To only let your company in, also check the account in :rust[`find_for_social_login`]:go[`FindForSocialLogin`]:php[`findForSocialLogin`], such as the `hd` value in :rust[`profile.raw`]:go[`profile.Raw`]:php[`$account->raw`].
:::

:rust[Laravel]:go[Laravel]:php[Socialite] sets `client_id`, `redirect_uri`, `response_type`, `scope`, `state` and the two `code_challenge` parameters itself. :rust[Your application doesn't start with one of these.]:go[Your application doesn't start with one of these.]:php[With one of these, the panel's test fails, and the panel shows an error while `APP_DEBUG` is on.]

## Adding another provider

:::rust
You may use a provider that isn't built into Laravel, such as GitLab in the sample above. Register it with `app.social().extend("gitlab", ..)`, as the [Laravel docs](https://laravel.com/rust/docs/0.x/social-login) explain, and pass the same name to `Provider::new`. Its keys are `GITLAB_CLIENT_ID` and `GITLAB_CLIENT_SECRET`.

If you need the name of a provider in your own code, call `name()` on it. `Provider::github().name()` returns `github`.
:::

:::go
You may use a provider that isn't built into Laravel, such as GitLab in the sample above. Register it with `app.SocialProvider`, as the [Laravel docs](https://laravel.com/go/docs/0.x/social-login) explain, and pass the same name to `accounts.NewProvider`. Give `app.SocialProvider` the keys, such as `ClientID: app.Env().String("GITLAB_CLIENT_ID")`. Halogen fills in the callback URL.

The button of such a provider always shows, also without keys.
:::

:::php
Socialite comes with drivers for GitLab, Bitbucket, Slack and others, and the community has [many more](https://socialiteproviders.com), such as Microsoft. Install the driver, add its keys to `config/services.php` and pass its name to `SocialProvider::make`. The driver must use OAuth 2.

To register a driver that you wrote yourself, use `Socialite::extend`, as the [Socialite docs](https://laravel.com/docs/13.x/socialite) explain.
:::

If you don't set a label, the button shows the provider's name as you wrote it.

:rust[Name each provider once. Your application doesn't start with the same one twice, or with an empty list.]:go[Name each provider once, in small letters with hyphens, such as `my-company`. Your application doesn't start with another kind of name, with the same one twice, or with an empty list.]:php[Name each provider once, in small letters with hyphens, such as `my-company`. With another kind of name, or with the same one twice, the panel's test fails, and the panel shows an error while `APP_DEBUG` is on. An empty list is always an error.]

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Providers | `social_login` | `SocialLogin` | `socialLogin` | Add the buttons to the login page. |
| Built-in provider | `Provider::github`, `Provider::google`, `Provider::microsoft` | `accounts.NewProvider` | `SocialProvider::make` | Use a provider that Laravel knows. |
| Other provider | `Provider::new` | `accounts.NewProvider` | `SocialProvider::make` | Use a provider that you registered. |
| Label | `label` | `Label` | `label` | Name the provider on its button. |
| Icon | `icon` | `Icon` | `icon` | Add an icon to the button. |
| Scopes | `scopes` | `Scopes` | `scopes` | Ask the provider for more. |
| Parameters | `with` | `Params` | `with` | Send the provider more with the user, such as `prompt`. |
| Provider name | `name` | | `$provider->name` | Read the name of a provider. |
| Sent data | `profile.raw` | `profile.Raw` | `$account->raw` | Read everything that the provider sent. |
| Matching user | `find_for_social_login` | `FindForSocialLogin` | `findForSocialLogin` | Find the user of an account. |
