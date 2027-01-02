---
title: Password Reset
description: Email a link to someone who forgot their password, and change the two pages that lead to a new one.
---

## Introduction

If someone forgets their password, you may let them choose another one. Call the :rust[`password_reset`]:go[`PasswordReset`]:php[`passwordReset`] method on your panel:

::include[../../rust/examples/shop/docs/users-and-access/src/password_reset.rs#users-and-access/password-reset/password-reset]{meta='title="src/admin/mod.rs" preview="A form with one Email address field, which asks for a password reset link."'}

::include[../../go/examples/shop/docs/users-and-access/password-reset/admin/panel.go#users-and-access/password-reset/password-reset]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/password-reset/password-reset]{meta='title="app/Providers/AdminPanelProvider.php"'}

The login page then shows a "Forgot password?" link, which opens this form at `/admin/forgot-password`. The user enters their email address and gets a link to a page where they set a new password.

:rust[They always enter their email address here, even if they [log in with a username](login.md#logging-in-with-a-username).]:go[They always enter their email address here, even if they [log in with a username](login.md#logging-in-with-a-username).]:php[Halogen keeps the tokens where Laravel's password broker does, in the `password_reset_tokens` table that comes with a Laravel application.]

:::go
Links open the route named `password.reset`, and an application has only one. If you have several panels, call `PasswordReset` on one of them.
:::

## Telling Halogen where to send the link

Halogen emails the user, so it needs their address. :rust[Implement `From<&User>` for Laravel's `Address`:]:go[Give your user model a `MailAddress` method, which makes it a `mail.Recipient`:]:php[Laravel's own user model has everything for this. If yours is another class, implement `Illuminate\Contracts\Auth\CanResetPassword` on it, and use the `Notifiable` trait.]

::include[../../rust/examples/shop/docs/users-and-access/src/password_reset.rs#users-and-access/password-reset/mail-address]{meta='title="src/models/user.rs"'}

::include[../../go/examples/shop/models/user.go#users-and-access/password-reset/mail-address]{meta='title="models/user.go"'}

The email is queued. Set up your application's mail and [run a queue worker](../production/queues-and-files.md), or nothing arrives.

::::php
:::warning
The link takes its host from the request. Turn on Laravel's `trustHosts` in `bootstrap/app.php`, so that a forged request can't put another host in it.
:::
::::

:rust[If you load users with a provider of your own and they log in with another column, implement `UserProvider::find_by_email` on it. A provider whose users log in with their email address already has it.]:go[If you load users with a provider of your own, implement `FindByEmail` on it, so that Halogen can find them by email address.]:php[If your panel has a guard of its own, `auth.passwords` in `config/auth.php` needs a broker for that guard's provider.]

## What the user sees

After a valid address, the form gives way to this answer: "If sam@example.com has an account, a reset link is on its way", with the address they entered. The answer is the same if no account has the address, or if your [access rule](index.md#panel-access) refuses the user. It also takes at least [the time you set for logins](login.md#make-every-attempt-take-as-long). The user may then send the link again, or enter another address.

The link works once, for 60 minutes. After that, the page offers to send another one. A user gets at most one email a minute, and each link replaces the one before it.:php[ You may change both times with `expire` and `throttle` in `config/auth.php`.]

When the password is saved, the user is logged out :rust[everywhere else]:go[everywhere else]:php[of the panel on every device] and returns to the login page.:php[ Pages outside the panel do the same if they use Laravel's `AuthenticateSession` middleware.]

Both forms have a limit. One network may send each of them twice a minute, and the second form may only be sent twice a minute for one address.

### Access tokens and connected apps

A reset also ends the user's [access tokens](../ai-and-api/access-tokens.md) and disconnects their [connected apps](../ai-and-api/oauth.md). This covers every panel :rust[with the same user type]:go[with the same user type]:php[that these users log in to], not only the one with the reset page. A script or an app is refused at its next call, and it can't renew its access.

Why? People often reset a password because someone else got into their account. That person may have created a token of their own, which would keep working after the password changed.

If anything ended, the login page tells the user: "Your access tokens and connected apps have stopped working. Set up again the ones you still need." The [activity log](../resources/activity-log.md#changes-to-an-account) has an entry for each one.

[Changing the password](profile.md#changing-the-password) on the profile keeps them, because the user has just typed their old password.

:::warning
Halogen only does this for a reset on the panel's own page. If your application has another reset page, or lets an admin set a colleague's password, [revoke the tokens in your code](../ai-and-api/access-tokens.md#revoking-tokens-in-code).
:::

If a script must keep working whatever happens to a colleague's password, create its token as a user made for that script.

## Changing the forms

You may replace both pages, the same way you [change the login form](login.md#changing-the-login-form). :rust[Implement `RequestPasswordReset` for the first one. Its `form` method receives the email field as `RequestPasswordResetFields`:]:go[Create the first one with `accounts.NewRequestPasswordReset`. Its `Form` method receives the email field as `accounts.RequestPasswordResetFields`:]:php[Extend `RequestPasswordReset` for the first one. Its `email` method gives you the panel's own field:]

::include[../../rust/examples/shop/docs/users-and-access/src/password_reset.rs#users-and-access/password-reset/request-page]{meta='title="src/admin/forgot_password.rs" preview="An information notice headed Use your work address, saying The link goes to the address you log in with, above the Email address field."'}

::include[../../go/examples/shop/docs/users-and-access/password-reset/pages/forgot_password.go#users-and-access/password-reset/request-page]{meta='title="admin/forgot_password.go"'}

::include[../../php/examples/shop/docs/app/Users/PasswordReset/ForgotPassword.php#users-and-access/password-reset/request-page]{meta='title="app/Admin/Pages/ForgotPassword.php"'}

:rust[Implement `ResetPassword` for the second one, whose `ResetPasswordFields` hold the email address, the password and its confirmation:]:go[Create the second one with `accounts.NewResetPassword`. Its `accounts.ResetPasswordFields` hold the email address, the password and its confirmation:]:php[Extend `ResetPassword` for the second one. Its `email`, `password` and `passwordConfirmation` methods give you the fields:]

::include[../../rust/examples/shop/docs/users-and-access/src/password_reset.rs#users-and-access/password-reset/reset-page]{meta='title="src/admin/new_password.rs" preview="A form with a read-only Email address, a New password field with the line Choose a strong password under it, and a Confirm password field."'}

::include[../../go/examples/shop/docs/users-and-access/password-reset/pages/new_password.go#users-and-access/password-reset/reset-page]{meta='title="admin/new_password.go"'}

::include[../../php/examples/shop/docs/app/Users/PasswordReset/NewPassword.php#users-and-access/password-reset/reset-page]{meta='title="app/Admin/Pages/NewPassword.php"'}

The address comes from the link, so the user can't change it.

Then pass both pages to :rust[`password_reset_pages`]:go[`PasswordResetPages`]:php[`passwordResetPages`]. It turns password reset on, so you don't need :rust[`password_reset`]:go[`PasswordReset`]:php[`passwordReset`] as well:

::include[../../rust/examples/shop/docs/users-and-access/src/password_reset.rs#users-and-access/password-reset/password-reset-pages]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/password-reset/pages/panel.go#users-and-access/password-reset/password-reset-pages]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/password-reset/password-reset-pages]{meta='title="app/Providers/AdminPanelProvider.php"'}

Keep the email field on the first page, and both password fields on the second. Without them, :rust[your application doesn't start]:go[your application doesn't start]:php[the panel's [test](../testing/index.md#starting-the-panel) fails, and the panel shows an error while `APP_DEBUG` is on].

### Checking the request first

Each page may refuse a request, as a [login page](login.md#checking-the-request-first) can. Use :rust[the trait's `authenticate` method]:go[`AuthenticateFunc`]:php[the page's `authenticate` method]. This store only sends links to people in its office:

::include[../../rust/examples/shop/docs/users-and-access/src/password_reset.rs#users-and-access/password-reset/request-check]{meta='title="src/admin/forgot_password.rs"'}

::include[../../go/examples/shop/docs/users-and-access/password-reset/check/forgot_password.go#users-and-access/password-reset/request-check]{meta='title="admin/forgot_password.go"'}

::include[../../php/examples/shop/docs/app/Users/PasswordReset/Office/ForgotPassword.php#users-and-access/password-reset/request-check]{meta='title="app/Admin/Pages/ForgotPassword.php"'}

On the first page, the check runs before Halogen looks for the account. On the second, it runs before Halogen checks the link.

Each page may also have [fields of its own](login.md#asking-for-something-else):rust[, whose type you name as `Data`. The check receives their values.]:go[, whose type you name in the brackets, as in `accounts.NewResetPassword[Captcha]()`. The check receives their values.]:php[. The check reads their values from the request.] Don't name one `email`, or on the second page `password`, `password_confirmation` or `token`, because the panel uses these names.

## Setting a password from the server [#from-the-server]

If the only administrator forgot their password, and the panel has no password reset or can't send mail, you set another one on the server. `make:halogen-user` doesn't help here, because it refuses an address that exists. Write a small command of your own:

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/password_reset.rs#users-and-access/password-reset/set-password]{meta='title="src/console/set_password.rs"'}

::include[../../go/examples/shop/docs/users-and-access/password-reset/commands/set_password.go#users-and-access/password-reset/set-password]{meta='title="commands/set_password.go"'}

::include[../../php/examples/shop/docs/routes/password.php#users-and-access/password-reset/set-password]{meta='title="routes/console.php"'}

:::rust
Add `mod set_password;` to `src/console/mod.rs`. Release your application, and run the command on the server:

```sh
./shop user:password olivia@example.com
```
:::

:::go
Add `&SetPassword{}` to the list in `commands/commands.go`. Release your application, and run the command on the server:

```sh
./shop user:password olivia@example.com
```
:::

:::php
Release your application, and run the command on the server:

```sh
php artisan user:password olivia@example.com
```
:::

The command asks for the password and hides it, so your shell's history doesn't keep it. Only the hash is stored.

To let a user who already exists into the panel, set what your [access rule](index.md#panel-access) reads in the same way, such as the `role` column.

If someone else may know the old password, also [revoke the user's access tokens](../ai-and-api/access-tokens.md#revoking-tokens-in-code), which this command leaves alone.

## Listening for resets

:rust[Halogen dispatches two events, which are in `halogen::events`:]:go[Halogen dispatches two events, which are in the `halogen` package:]:php[You may listen for Laravel's own events, which are in `Illuminate\Auth\Events`:]

:::rust
- `PasswordResetRequested` each time Halogen accepts a request for a link, for an unknown address too. This helps you notice someone trying many of them. It isn't dispatched for an invalid form, a request that your own check refuses, or one over the limit.
- `PasswordReset` once a password is saved.
:::

:::go
- `PasswordResetRequested` each time Halogen accepts a request for a link, for an unknown address too. This helps you notice someone trying many of them. It isn't dispatched for an invalid form, a request that your own check refuses, or one over the limit.
- `PasswordReset` once a password is saved.
:::

:::php
- `PasswordResetLinkSent` when a link goes out, so never for an unknown address.
- `PasswordReset` once a password is saved.
:::

## Available methods

These are the methods of the panel:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Password reset | `password_reset` | `PasswordReset` | `passwordReset` | Add the two pages and the link on the login page. |
| Pages of your own | `password_reset_pages` | `PasswordResetPages` | `passwordResetPages` | Use your own forms. |

A page of your own has these:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| First page | `RequestPasswordReset` | `accounts.NewRequestPasswordReset` | `RequestPasswordReset` | Declare the page that asks for a link. |
| Second page | `ResetPassword` | `accounts.NewResetPassword` | `ResetPassword` | Declare the page that sets the password. |
| Extra fields | `Data` | The type of the page | `$columns->input()` | Declare fields of your own. |
| Form | `form` | `Form` | `form` | Arrange the fields. |
| Check | `authenticate` | `AuthenticateFunc` | `authenticate` | Refuse a request first. |
