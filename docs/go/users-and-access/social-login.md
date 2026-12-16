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

Pass the providers to `Panel.SocialLogin`, from Halogen's `accounts` package, in the order their buttons should appear. Shop offers GitHub first.

::include[../../../go/examples/shop/docs/users-and-access/social-login/admin/panel.go#users-and-access/social-login/1]{meta='title="admin/panel.go"'}

Halogen supplies translated labels for `social.GitHub`, `social.Google` and `social.Microsoft`. Configure the client ID and secret for each provider you offer. The panel omits unconfigured built-in clients from the login page and returns `404` on their routes.

## Configure the callback

For the admin panel, register `https://shop.example.com/admin/auth/github/callback` with GitHub, using your own application's origin. Then set the client ID and secret in the application's environment.

```ini {title=".env"}
GITHUB_CLIENT_ID=
GITHUB_CLIENT_SECRET=
```

The button opens `{panel}/auth/{provider}/redirect`, and each panel names its own callback on the request's host. Two panels can offer one provider when its OAuth application allows both URLs. `GITHUB_REDIRECT_URI` stays free for a social login of the application's own.

A provider that the application registers itself keeps the client it was registered with. Set that client's `RedirectURI` to the panel's callback, such as `/admin/auth/gitlab/callback`.

Laravel for Go checks the OAuth state against the session before the panel looks the profile up. See [Social login](https://laravel.com/go/docs/0.x/social-login#configuration) for each provider's settings.

## Match the returned profile

The user model finds the account of a profile: the panel's user type implements `accounts.HasSocialLogin` with `FindForSocialLogin`. Shop accepts a verified address that belongs to an existing team member. Looking up `models.User` keeps storefront customers separate, even if they use the same provider.

::include[../../../go/examples/shop/models/user.go#users-and-access/social-login/3]{meta='title="models/user.go"'}

The panel calls the method on a new `User`, so it reads nothing of its receiver. A call of `SocialLogin` on a panel whose user type has no `FindForSocialLogin` doesn't compile, and the compiler's error names the missing method.

`VerifiedEmail` returns an empty string when the provider hasn't verified the address. Return `nil, nil` to refuse a profile, as Laravel for Go's `FindByEmail` does when no user matches. Return an error if the lookup itself fails.

For a link that survives email changes, store `profile.Provider` and `profile.ID` together as a unique pair. If the lookup can create accounts, check your invitation or sign-up requirements before creating one.

Leave the password of such an account empty, so that `AuthPassword` returns an empty string. A recent login then [confirms who they are](password-confirmation.md#what-counts-as-a-confirmation). With a random hash in its place, the panel asks for a password that nobody knows, until the user [sets one by email](password-reset.md).

## Apply admission and challenges

Halogen checks panel access for the matched account. A user with an enabled second factor must complete [its challenge](mfa.md#complete-challenges-and-enrollment). Successful login dispatches `halogen.LoggedIn` and takes the user to the intended destination.

Cancellation returns to login without counting a failure. An unmatched profile or a refused account dispatches `halogen.LoginFailed`. Each failure counts against both the provider account and IP pair and the shared IP limit. Five failures in a minute exhaust the pair's allowance. While either limit applies, Halogen dispatches `halogen.Lockout` and returns to login.

Laravel for Go's [own login events](login.md#observe-failures-and-success) fire beside these. Both name the login by provider and account ID, such as `github:1234`.

## Customize the offered button

Use `Label` and `Icon` to identify a work account. `Scopes` adds to the provider's defaults. This variant assumes you've [registered GitLab](https://laravel.com/go/docs/0.x/social-login#adding-providers) under `gitlab` with the `openid` and `profile` scopes. The lookup also needs the email address.

::include[../../../go/examples/shop/docs/users-and-access/social-login/admin/panel.go#users-and-access/social-login/4]{meta='title="admin/panel.go"'}

Use a unique kebab-case name for each provider. The panel reports configuration problems at boot.

```text
halogen: SocialLogin needs at least one provider
halogen: give each social login provider a kebab-case name
halogen: social login provider "github" is listed twice: offer it once
```

## See also

- Explanation: [Users and access](index.md)
- How-to: [Verify email changes](email-change.md)
- How-to: [Configure multi-factor authentication](mfa.md)
- Testing: [Test account flows](../testing/accounts.md)
- How-to: [Trace requests and audit security](../deployment/observability.md)
