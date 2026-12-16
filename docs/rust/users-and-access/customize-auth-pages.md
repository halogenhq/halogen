---
title: "Customize account forms"
description: Arrange the supplied account fields and validate extra typed input before credential or reset-token checks.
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

Add a team notice, rearrange fields or validate extra input while keeping the panel's [login](login.md) and [password recovery](password-reset.md) checks. Each `TeamLogin` below shows a separate way to implement the same trait.

## Lay out the login form

In `src/admin/login.rs`, implement `halogen::auth::Login` for `TeamLogin`. Set `User` to Shop's model and `Data` to `()`. The `form` method places an informational `Callout` above the supplied `LoginFields<()>`.

::include[../../../rust/examples/shop/docs/users-and-access/src/customize_auth_pages.rs#users-and-access/customize-auth-pages/1]{meta='title="src/admin/login.rs"'}

Declare `mod login` in `src/admin/mod.rs`. Register `login::TeamLogin` with `Panel::login` on the builder that selects your renderer.

::include[../../../rust/examples/shop/docs/users-and-access/src/customize_auth_pages.rs#users-and-access/customize-auth-pages/2]{meta='title="src/admin/mod.rs"'}

The form starts with one column and accepts [layout components](../layouts/compose.md). The panel still checks credentials, admission and failure limits.

## Arrange the supplied fields

Destructure `LoginFields` into `login`, `password` and `remember`. Put the first two in **Your account** with a hint about the invitation address. Leave **Remember me** below the section.

::include[../../../rust/examples/shop/docs/users-and-access/src/customize_auth_pages.rs#users-and-access/customize-auth-pages/3]{meta='title="src/admin/login.rs"'}

Keep both login and password in the form. The panel uses the login value after dehydration for account lookup and the throttle key. Normalizing it changes both.

## Check the request before credentials

Use the async `authenticate` hook for checks that need the request. This implementation accepts the two addresses in `SHOP_NETWORK` and attaches an `InvalidInput` error to `email` for other addresses.

::include[../../../rust/examples/shop/docs/users-and-access/src/customize_auth_pages.rs#users-and-access/customize-auth-pages/4]{meta='title="src/admin/login.rs"'}

Use your own office and warehouse addresses and configure trusted proxies before relying on `request.ip()`. The hook runs after field validation and before password verification. A refusal counts as a failed login. The request has yet to prove the user's identity.

## Collect extra input

For a required acknowledgement, derive `Input`, `Serialize` and `Deserialize` on `TeamAccount`. Set `Data = TeamAccount` so both `Form` and `LoginFields` use that type.

::include[../../../rust/examples/shop/docs/users-and-access/src/customize_auth_pages.rs#users-and-access/customize-auth-pages/5]{meta='title="src/admin/login.rs"'}

The checkbox binds to `acknowledges_team_account`. Its `accepted()` rule runs alongside the supplied field rules. Credentials and panel admission still have to pass.

## Replace the password reset pages

Define both page types in the reset module. `ForgotPassword` implements `RequestPasswordReset` and adds a notice above the email address. `NewPassword` implements `ResetPassword` and adds help text to the new password. Both forms carry the address as `email`, whatever your users log in with.

::include[../../../rust/examples/shop/docs/users-and-access/src/customize_auth_pages.rs#users-and-access/customize-auth-pages/6]{meta='title="src/admin/password_reset.rs"'}

Use the final `password_reset_pages::<ForgotPassword, NewPassword>()` call on your panel with its renderer. Each page can declare extra `Data` and an `authenticate` hook.

On submission, the hook follows field validation and precedes account lookup or token checking. Opening a reset link checks the token and admission to choose the form or expired-link page. That GET skips the submit hook. Accepted link requests give the same answer regardless of account lookup.

## Delegate login to the application

For a shared login, call `without_login()` and mark the application handler with `#[laravel::auth::page(login)]`. Redirect to the intended page to return users to the selected panel. [Social login](social-login.md) buttons require the panel's own login page.

After `auth.login(&user)`, the handler calls `halogen::auth::record_login(&session, &user)`. The panel reads that record where [a login counts as a confirmation](password-confirmation.md#what-counts-as-a-confirmation). Without it, a user who has no password can't confirm, and the set-up of a required second factor asks for the password again.

## See also

- **Explanation** [Users and access](index.md)
- **Reference** [Content components](../layouts/content.md)
- **Testing** [Test account flows](../testing/accounts.md)
