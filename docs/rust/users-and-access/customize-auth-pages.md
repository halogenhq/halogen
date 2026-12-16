---
title: "Customize account forms"
description: Lay out the login and password reset fields, ask for more input and check a request before its credentials.
type: how-to
related:
  - users-and-access/login
  - layouts/compose
  - layouts/content
  - concepts/security
  - testing/accounts
prerequisites:
  - users-and-access/login
filament: login
---

A page of your own can show a notice, group the fields or ask one more question, while the panel keeps checking the [login](login.md) and the [password reset](password-reset.md). The first five samples each give Shop another version of one type, `TeamLogin`.

## Lay out the login form

A login page implements `halogen::auth::Login`. `User` is the panel's user, and `Data` the input of the fields that you add, `()` with none. `form` receives the form and the panel's own `LoginFields`, and returns the whole form. Here a `Callout` stands above them:

::include[../../../rust/examples/shop/docs/users-and-access/src/customize_auth_pages.rs#users-and-access/customize-auth-pages/1]{meta='title="src/admin/login.rs"'}

Declare `mod login` in `src/admin/mod.rs`, and give the page to the panel with `Panel::login`:

::include[../../../rust/examples/shop/docs/users-and-access/src/customize_auth_pages.rs#users-and-access/customize-auth-pages/2]{meta='title="src/admin/mod.rs"'}

The form has one column and takes any [layout component](../layouts/compose.md). Credentials, panel access and the limits on failed logins stay the panel's.

## Arrange the supplied fields

`LoginFields` holds `login`, `password` and `remember`. Each is an ordinary field builder that already has its label, its autocomplete token and its rules, so you place it where you want and change only what differs. This page puts the first two in a **Your account** section, with helper text that names the invitation's address, and leaves **Remember me** below it:

::include[../../../rust/examples/shop/docs/users-and-access/src/customize_auth_pages.rs#users-and-access/customize-auth-pages/3]{meta='title="src/admin/login.rs"'}

Keep the login and the password in the form. The panel looks the account up by the value that the login field submits, after its dehydration, and counts failures against that same value.

## Check the request before credentials

`authenticate` receives your data and the request, after the form's rules pass and before the password is checked. This one accepts the two addresses of `SHOP_NETWORK` and refuses any other with an `InvalidInput` error on `email`:

::include[../../../rust/examples/shop/docs/users-and-access/src/customize_auth_pages.rs#users-and-access/customize-auth-pages/4]{meta='title="src/admin/login.rs"'}

A refusal counts as a failed login. Nobody is signed in yet, so write a message that doesn't say whether the account exists. `request.ip()` is the client's address only when the application trusts its proxies.

## Collect extra input

The fields that you add are an input type that derives `Input`, `Serialize` and `Deserialize`. `Data = TeamAccount` makes it the type of both `Form` and `LoginFields`, and the checkbox binds to its `acknowledges_team_account`:

::include[../../../rust/examples/shop/docs/users-and-access/src/customize_auth_pages.rs#users-and-access/customize-auth-pages/5]{meta='title="src/admin/login.rs"'}

The checkbox's `accepted()` rule validates with the panel's own fields, so one answer names everything that is wrong. `authenticate` receives the validated input, which is where a captcha's token is checked. The credentials and the panel's access rule still decide.

## Replace the password reset pages

`RequestPasswordReset` is the page that asks for a link, and `ResetPassword` the one that sets the new password. Both have the same `form` and `authenticate`, over the fields of their own page. Here `ForgotPassword` adds a notice above the address, and `NewPassword` helper text under the new password:

::include[../../../rust/examples/shop/docs/users-and-access/src/customize_auth_pages.rs#users-and-access/customize-auth-pages/6]{meta='title="src/admin/password_reset.rs"'}

`password_reset_pages::<ForgotPassword, NewPassword>()` turns the recovery on with the two. Both forms carry the address as `email`, whatever your users log in with.

On the first page, `authenticate` runs before the account is looked up. On the second, it runs before the token is checked. Opening a link checks the token and the user's access to choose between the form and the expired link's page, and doesn't run it. The request for a link gives one answer, whether or not an account matched.

## Delegate login to the application

When the application has a login page of its own, call `without_login()` and mark its handler with `#[laravel::auth::page(login)]`. The panel then sends guests there, and a redirect to the intended page returns them to the panel they asked for. [Social login](social-login.md) buttons show on the panel's login page, so the two can't be combined.

After `auth.login(&user)`, the handler calls `halogen::auth::record_login(&session, &user)`. The panel reads that record where [a login counts as a confirmation](password-confirmation.md#what-counts-as-a-confirmation). Without it, a user who has no password can't confirm, and the set-up of a required second factor asks for the password again.

## See also

- **Explanation** [Users and access](index.md)
- **Reference** [Content components](../layouts/content.md)
- **How-to** [Let users reset a password](password-reset.md)
- **Testing** [Test account flows](../testing/accounts.md)
