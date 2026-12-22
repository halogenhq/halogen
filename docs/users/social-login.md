---
title: Social Login
description: Offer social sign-in on the login page and match each provider identity to an existing panel user.
type: how-to
related:
  - users-and-access/login
  - users-and-access/registration
  - users-and-access/mfa
  - test-and-deploy/test-actions
---

Let team members sign in with GitHub or Google using the panel's [login page](login.md).

::include[../../rust/examples/shop/docs/users-and-access/src/social_login.rs#users-and-access/social-login/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/social-login/admin/panel.go#users-and-access/social-login/1]{meta='title="admin/panel.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Providers | `social_login` | `SocialLogin` | Lists the providers to offer. |
| Built-ins | `Provider::github`, `google`, `microsoft` | `accounts.NewProvider` with `social.GitHub`, `social.Google`, `social.Microsoft` | Uses Laravel's provider configuration. |
| Other provider | `Provider::new` | `accounts.NewProvider` | Names a provider registered by the application. |
| Button | `label`, `icon` | `Label`, `Icon` | Changes the provider's name and icon on the page. |
| Permissions | `scopes` | `Scopes` | Requests additional scopes. |

## Configure the callback

Register the full callback URL with each provider. For Shop's GitHub application, use `https://shop.example.com/admin/auth/github/callback`. Register each panel's own URL when several panels share a client.

Set `GITHUB_CLIENT_ID` and `GITHUB_CLIENT_SECRET` in the application environment. The built-in button appears once the client is configured. It opens `{panel}/auth/{provider}/redirect`. The panel supplies its own callback for built-in clients, so `GITHUB_REDIRECT_URI` can still serve the application's login.

:go[For a provider you register yourself, set the client's `RedirectURI` to the panel callback.]

## Match the returned profile

Implement :rust[`HasSocialLogin::find_for_social_login`]:go[`accounts.HasSocialLogin` with `FindForSocialLogin`] on the user type.

::include[../../rust/examples/shop/docs/users-and-access/src/social_login.rs#users-and-access/social-login/3]{meta='title="src/models/user.rs"'}

::include[../../go/examples/shop/models/user.go#users-and-access/social-login/3]{meta='title="models/user.go"'}

:::warning
Matching by email can give someone another user's account if the provider hasn't verified the address. Use :rust[`verified_email()`]:go[`VerifiedEmail()`] or store the provider and its user ID together.
:::

Return :rust[`Ok(None)`]:go[`nil, nil`] to refuse a profile. Return an error if the lookup failed. The panel applies the [login limits](login.md#limit-failed-logins) to the network and the provider identity, such as `github:1234`. Matching an account still requires [panel admission](index.md#panel-access) and any [second factor](mfa.md) the user enabled.

## Label a work account

Use the provider's label to distinguish a company account from a personal one. Request the scopes your lookup needs.

::include[../../rust/examples/shop/docs/users-and-access/src/social_login.rs#users-and-access/social-login/4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/social-login/admin/panel.go#users-and-access/social-login/4]{meta='title="admin/panel.go"'}

Boot requires at least one provider, distinct names and the panel's login page. Remove :rust[`without_login`]:go[`WithoutLogin`] if you want the panel to offer these buttons.
