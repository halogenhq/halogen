---
title: "Connect social login"
description: Offer configured OAuth providers and resolve their verified profiles to application accounts under panel admission.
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

Add provider buttons to [login](login.md) and match each returning profile to a local account. The panel still checks admission and any required second factor.

## Offer providers

Import `Provider` from `halogen::auth::social`. Add the GitHub and Google providers to your panel alongside its renderer.

::include[../../../rust/examples/shop/docs/users-and-access/src/social_login.rs#users-and-access/social-login/1]{meta='title="src/admin/mod.rs"'}

The GitHub, Google and Microsoft constructors supply names and translated labels. A button appears when the application has a client ID and secret for that provider.

## Configure the callback

At the provider, register the panel's `{panel}/auth/{provider}/callback` URL as the OAuth application's callback. For GitHub on Shop, that is `https://shop.example.com/admin/auth/github/callback`. Then set the client ID and secret.

```ini {title=".env"}
GITHUB_CLIENT_ID=Ov23li...
GITHUB_CLIENT_SECRET=4f1c...
```

The button starts at `{panel}/auth/{provider}/redirect`, and each panel names its own callback on the request's host. Two panels can offer one provider when its OAuth application allows both URLs. `GITHUB_REDIRECT_URI` stays free for a social login of the application's own.

Laravel for Rust checks the OAuth state on return. See [Social login](https://laravel.com/rust/docs/0.x/social-login#configuration) for each provider's settings.

## Match the returned profile

Implement `HasSocialLogin` for your authenticatable model. The async `find_for_social_login` method receives `&social::User` and returns `laravel::Result<Option<Self>>`.

::include[../../../rust/examples/shop/docs/users-and-access/src/social_login.rs#users-and-access/social-login/3]{meta='title="src/models/user.rs"'}

The lookup uses `verified_email()` and returns the first matching user. An unverified or unknown address yields `None`. This implementation creates no accounts.

For a persistent link, store `profile.provider` and `profile.id` together. That pair can identify the account across email changes. If you create users from provider profiles, apply your sign-up requirements before returning a user.

Leave the password of such a user null, and have `auth_password()` return `None`. A recent login then [confirms who they are](password-confirmation.md#what-counts-as-a-confirmation). With a random hash in its place, the panel asks for a password that nobody knows, until the user [sets one by email](password-reset.md).

## Apply admission and challenges

The panel checks [admission](panel-access.md) for a matched account, then challenges users with an enabled second factor. Completed login dispatches `LoggedIn` and follows the intended redirect.

Cancellation returns to login with feedback. An unmatched profile or refused account dispatches `LoginFailed` and counts against the provider-account and IP pair and the shared IP limit. A lockout lasts until the limit allows another attempt.

Laravel's [own login events](login.md#observe-failures-and-success) fire beside these. Both name the login by provider and account ID, such as `github:1234`.

## Customize the offered button

Use `label` and `icon` to present Microsoft as **Shop account**. This panel also names a GitLab driver registered by the application and requests the `read_user` scope.

::include[../../../rust/examples/shop/docs/users-and-access/src/social_login.rs#users-and-access/social-login/4]{meta='title="src/admin/mod.rs"'}

Request only the scopes your lookup needs. At boot, the panel checks for at least one provider, unique names and a panel login page.

```text
its social login has no providers: pass at least one, such as `Provider::github()`
its social login offers the provider `github` twice: list each provider once
it has a social login and no login page, where its buttons show: drop `without_login()`
```

## See also

- **Explanation** [Users and access](index.md)
- **How-to** [Configure second factors](mfa.md)
- **Reference** [Security events](../reference/events.md)
- **Testing** [Test account flows](../testing/accounts.md)
