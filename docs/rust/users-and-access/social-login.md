---
title: "Connect social login"
description: Offer provider buttons on the login page and match verified profiles to existing staff accounts before checking panel access.
type: how-to
related:
  - users-and-access/login
  - users-and-access/mfa
  - users-and-access/panel-access
  - testing/accounts
prerequisites:
  - users-and-access/login
filament: Social login plugin
---

Let staff sign in to Shop with a work account. The provider identifies the person, the user model finds a staff account and the [panel access rule](panel-access.md) decides whether that account may enter.

## Offer providers

Pass the providers to `Panel::social_login`, from `halogen::auth::social`, in the order that their buttons show. Shop offers GitHub first:

::include[../../../rust/examples/shop/docs/users-and-access/src/social_login.rs#users-and-access/social-login/1]{meta='title="src/admin/mod.rs"'}

`Provider::github()`, `Provider::google()` and `Provider::microsoft()` come with their names and translated labels. A button shows once the application has a client ID and secret for its provider.

## Configure the callback

At the provider, register the panel's callback, `{panel}/auth/{provider}/callback`, with your own application's origin. For GitHub on Shop, that is `https://shop.example.com/admin/auth/github/callback`. Then set the client ID and secret in the application's environment:

```ini {title=".env"}
GITHUB_CLIENT_ID=
GITHUB_CLIENT_SECRET=
```

The button opens `{panel}/auth/{provider}/redirect`, and each panel names its own callback on the request's host. Two panels can offer one provider when its OAuth application allows both URLs. `GITHUB_REDIRECT_URI` stays free for a social login of the application's own.

Laravel for Rust checks the OAuth state on the way back, before the panel looks the profile up. See [Social login](https://laravel.com/rust/docs/0.x/social-login#configuration) for each provider's settings.

## Match the returned profile

The user model finds the account of a profile: it implements `HasSocialLogin`, whose async `find_for_social_login` receives a `&social::User` and returns `laravel::Result<Option<Self>>`. Shop accepts a verified address that belongs to an existing team member:

::include[../../../rust/examples/shop/docs/users-and-access/src/social_login.rs#users-and-access/social-login/3]{meta='title="src/models/user.rs"'}

`verified_email()` is `None` when the provider hasn't verified the address. Return `Ok(None)` to refuse a profile, and an error when the lookup itself fails. This lookup creates no accounts.

For a link that survives email changes, store `profile.provider` and `profile.id` together as a unique pair. If the lookup can create accounts, check your invitation or sign-up requirements before creating one.

Leave the password of such an account null, so that `auth_password()` returns `None`. A recent login then [confirms who they are](password-confirmation.md#what-counts-as-a-confirmation). With a random hash in its place, the panel asks for a password that nobody knows, until the user [sets one by email](password-reset.md).

## Apply admission and challenges

The panel checks [panel access](panel-access.md) for the matched account. A user with an enabled second factor must pass [its challenge](mfa.md#complete-challenges-and-enrollment). A completed login dispatches `LoggedIn` and goes to the intended page.

A cancellation returns to the login page with a message. An unmatched profile or a refused account dispatches `LoginFailed`, and counts against the provider account's limit on that network and against the network's [login limit](login.md#limit-failed-logins). While either limit holds, the panel returns to the login page.

Laravel for Rust's [own login events](login.md#observe-failures-and-success) fire beside these. Both name the login by provider and account ID, such as `github:1234`.

## Customize the offered button

`label` and `icon` present Microsoft as **Shop account**. This panel also offers a GitLab driver that the application registers, and asks for its `read_user` scope:

::include[../../../rust/examples/shop/docs/users-and-access/src/social_login.rs#users-and-access/social-login/4]{meta='title="src/admin/mod.rs"'}

Ask only for the scopes that your lookup needs. The boot refuses a social login without providers, with one provider twice, or on a panel without its own login page:

```text
its social login has no providers: pass at least one, such as `Provider::github()`
its social login offers the provider `github` twice: list each provider once
it has a social login and no login page, where its buttons show: drop `without_login()`
```

## See also

- **Explanation** [Users and access](index.md)
- **How-to** [Configure multi-factor authentication](mfa.md)
- **Reference** [Security events](../reference/events.md)
- **Testing** [Test account flows](../testing/accounts.md)
