---
title: Connect social login
description: Offer provider buttons on the login page and match verified profiles to existing staff accounts before checking panel access.
type: how-to
related:
  - users-and-access/panel-access
  - users-and-access/email-verification
  - users-and-access/mfa
  - testing/authorization
prerequisites:
  - users-and-access
filament: Social login plugin
---

Let staff sign in to Shop with a work account. The provider identifies the person, the user model finds a staff account and the [panel access rule](panel-access.md) decides whether that account may enter.

## Offer providers

Pass the providers to `Panel.SocialLogin` in the order that their buttons show. `accounts.NewProvider` takes the name of one of Laravel for Go's `social` providers. Shop offers GitHub first:

::include[../../../go/examples/shop/docs/users-and-access/social-login/admin/panel.go#users-and-access/social-login/1]{meta='title="admin/panel.go"'}

Halogen comes with translated labels for `social.GitHub`, `social.Google` and `social.Microsoft`. Configure the client ID and secret for each provider you offer. The panel leaves a built-in provider without a client off the login page, and answers `404` on its routes.

## Configure the callback

For the admin panel, register `https://shop.example.com/admin/auth/github/callback` with GitHub, with your own application's origin. Then set the client ID and secret in the application's environment:

```ini {title=".env"}
GITHUB_CLIENT_ID=
GITHUB_CLIENT_SECRET=
```

The button opens `{panel}/auth/{provider}/redirect`, and each panel names its own callback on the request's host. Two panels can offer one provider when its OAuth application allows both URLs. `GITHUB_REDIRECT_URI` stays free for a social login of the application's own.

A provider that the application registers itself keeps the client it was registered with. Set that client's `RedirectURI` to the panel's callback, such as `/admin/auth/gitlab/callback`.

Laravel for Go checks the OAuth state against the session before the panel looks the profile up. See [Social login](https://laravel.com/go/docs/0.x/social-login#configuration) for each provider's settings.

## Match the returned profile

The user model finds the account of a profile: the panel's user type implements `accounts.HasSocialLogin` with `FindForSocialLogin`. Shop accepts a verified address that belongs to an existing team member. Looking up `models.User` keeps storefront customers apart, even when they use the same provider:

::include[../../../go/examples/shop/models/user.go#users-and-access/social-login/3]{meta='title="models/user.go"'}

The panel calls the method on a new `User`, so it reads nothing of its receiver. A call of `SocialLogin` on a panel whose user type has no `FindForSocialLogin` doesn't compile, and the compiler's error names the missing method.

`VerifiedEmail` returns an empty string when the provider hasn't verified the address. Return `nil, nil` to refuse a profile, as Laravel for Go's `FindByEmail` does when no user matches, and an error when the lookup itself fails.

For a link that survives email changes, store `profile.Provider` and `profile.ID` together as a unique pair. If the lookup can create accounts, check your invitation or sign-up requirements before creating one.

Leave the password of such an account empty, so that `AuthPassword` returns an empty string. A recent login then [confirms who they are](password-confirmation.md#what-counts-as-a-confirmation). With a random hash in its place, the panel asks for a password that nobody knows, until the user [sets one by email](password-reset.md).

## Apply admission and challenges

The panel checks [panel access](panel-access.md) for the matched account. A user with an enabled second factor must pass [its challenge](mfa.md#complete-challenges-and-enrollment). A completed login dispatches `halogen.LoggedIn` and goes to the intended page.

A cancellation returns to the login page with a message, and counts no failure. An unmatched profile or a refused account dispatches `halogen.LoginFailed`. Each failure counts against the provider account's limit on that network, five a minute, and against the network's [login limit](login.md#limit-failed-logins). While either limit holds, the panel dispatches `halogen.Lockout` and returns to the login page.

Laravel for Go's [own login events](login.md#observe-failures-and-success) fire beside these. Both name the login by provider and account ID, such as `github:1234`. [Security events](../reference/events.md) lists the panel's.

## Customize the offered button

`Label` and `Icon` present Microsoft as **Shop account**. `Scopes` adds to the provider's defaults. This variant offers GitLab, which the application [registers](https://laravel.com/go/docs/0.x/social-login#adding-providers) under `gitlab` with the `openid` and `profile` scopes, and asks for the email address that the lookup needs:

::include[../../../go/examples/shop/docs/users-and-access/social-login/admin/panel.go#users-and-access/social-login/4]{meta='title="admin/panel.go"'}

Give each provider a unique kebab-case name. The boot refuses a social login without providers, a provider with another name or listed twice, and a social login on a panel without its own login page:

```text
halogen: SocialLogin needs at least one provider
halogen: give each social login provider a kebab-case name
halogen: social login provider "github" is listed twice: offer it once
halogen: the admin panel has a social login and no login page, where its buttons show: drop WithoutLogin
```

## See also

- Explanation: [Users and access](index.md)
- How-to: [Configure multi-factor authentication](mfa.md)
- Reference: [Security events](../reference/events.md)
- Testing: [Test account flows](../testing/accounts.md)
