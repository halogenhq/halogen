---
title: Password Reset
description: Email a link to someone who forgot their password, and change the two pages that lead to a new one.
type: how-to
related:
  - users/login
  - users/registration
  - users/profile
  - production/queues-and-files
  - reference/events
api:
  rust: halogen::Panel::password_reset
  go: halogenhq.dev/halogen.Panel.PasswordReset
---

## Introduction

Sooner or later someone forgets their password. You may let them choose another one by calling the :rust[`password_reset`]:go[`PasswordReset`] method on your panel:

::include[../../rust/examples/shop/docs/users-and-access/src/password_reset.rs#users-and-access/password-reset/password-reset]{meta='title="src/admin/mod.rs" preview="A form with one Email address field, which asks for a password reset link."'}

::include[../../go/examples/shop/docs/users-and-access/password-reset/admin/panel.go#users-and-access/password-reset/password-reset]{meta='title="admin/panel.go"'}

The login page then shows a "Forgot password?" link. It opens this form at `/admin/forgot-password`. The user enters their email address and gets a link to a page where they set a new password.

They always enter their email address here, even if they [log in with a username](login.md#logging-in-with-a-username).

:::go
Links open the route named `password.reset`, and an application has only one. If you have several panels, call `PasswordReset` on one of them.
:::

## Telling Halogen where to send the link

Halogen emails the user, so it needs their address. :rust[Implement `From<&User>` for Laravel's `Address`:]:go[Give your user model a `MailAddress` method, which makes it a `mail.Recipient`:]

::include[../../rust/examples/shop/docs/users-and-access/src/password_reset.rs#users-and-access/password-reset/mail-address]{meta='title="src/models/user.rs"'}

::include[../../go/examples/shop/models/user.go#users-and-access/password-reset/mail-address]{meta='title="models/user.go"'}

Halogen queues the email. Set up the mail of your application and [run a queue worker](../production/queues-and-files.md), or nothing arrives.

:rust[If you load users with a provider of your own and they log in with another column, implement `UserProvider::find_by_email` on it. A provider whose users log in with their email address already has it.]:go[If you load users with a provider of your own, implement `FindByEmail` on it, so that Halogen can find them by email address.]

## What the user sees

Whatever valid address someone enters, the form answers "If an account matches, we've emailed it a link to reset its password." It says the same when no account has the address, or when your [access rule](index.md#panel-access) refuses the user. The answer also takes at least [the time you set for logins](login.md#make-every-attempt-take-as-long).

The link works once, for 60 minutes. After that, the page offers to send another one. A user gets at most one email a minute, and each link replaces the one before it.

When the password is saved, the user is logged out everywhere else and returns to the login page.

A network may send the first form twice a minute. It may also send the second one twice a minute, and so may one address.

## Changing the addresses

The two pages are at `/forgot-password` and `/reset-password` under the panel. You may rename them using :rust[`request_password_reset_route_slug` and `reset_password_route_slug`]:go[`RequestPasswordResetRouteSlug` and `ResetPasswordRouteSlug`]:

::include[../../rust/examples/shop/docs/users-and-access/src/password_reset.rs#users-and-access/password-reset/route-slugs]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/password-reset/slugs/panel.go#users-and-access/password-reset/route-slugs]{meta='title="admin/panel.go"'}

The link in the email follows the second name. Its token comes after that name, as in `/admin/new-password/{token}`.

:::go
If the [store](tenancy.md) comes right after the panel in your addresses, the token comes before the name: `/admin/{token}/new-password`.
:::

## Changing the forms

You may replace both pages, the same way you [change the login form](login.md#changing-the-login-form). :rust[Implement `RequestPasswordReset` for the first one. Its `form` method receives the email field as `RequestPasswordResetFields`:]:go[Create the first one with `accounts.NewRequestPasswordReset`. Its `Form` method receives the email field as `accounts.RequestPasswordResetFields`:]

::include[../../rust/examples/shop/docs/users-and-access/src/password_reset.rs#users-and-access/password-reset/request-page]{meta='title="src/admin/forgot_password.rs" preview="An information notice headed Use your work address, saying The link goes to the address you log in with, above the Email address field."'}

::include[../../go/examples/shop/docs/users-and-access/password-reset/pages/forgot_password.go#users-and-access/password-reset/request-page]{meta='title="admin/forgot_password.go"'}

:rust[Implement `ResetPassword` for the second one, whose `ResetPasswordFields` hold the email address, the password and its confirmation:]:go[Create the second one with `accounts.NewResetPassword`. Its `accounts.ResetPasswordFields` hold the email address, the password and its confirmation:]

::include[../../rust/examples/shop/docs/users-and-access/src/password_reset.rs#users-and-access/password-reset/reset-page]{meta='title="src/admin/new_password.rs" preview="A form with a read-only Email address, a New password field with the line Choose a strong password under it, and a Confirm password field."'}

::include[../../go/examples/shop/docs/users-and-access/password-reset/pages/new_password.go#users-and-access/password-reset/reset-page]{meta='title="admin/new_password.go"'}

The address comes from the link, so the user can't change it.

Then pass both pages to :rust[`password_reset_pages`]:go[`PasswordResetPages`]. It turns password reset on, so you don't need :rust[`password_reset`]:go[`PasswordReset`] as well:

::include[../../rust/examples/shop/docs/users-and-access/src/password_reset.rs#users-and-access/password-reset/password-reset-pages]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/password-reset/pages/panel.go#users-and-access/password-reset/password-reset-pages]{meta='title="admin/panel.go"'}

Keep the email field on the first page, and both password fields on the second. :rust[The pages can't do their work without them.]:go[Your application doesn't start without them.]

### Checking the request first

Each page may refuse a request, as a [login page](login.md#checking-the-request-first) can. Use :rust[the trait's `authenticate` method]:go[`AuthenticateFunc`]. This store only sends links to people in its office:

::include[../../rust/examples/shop/docs/users-and-access/src/password_reset.rs#users-and-access/password-reset/request-check]{meta='title="src/admin/forgot_password.rs"'}

::include[../../go/examples/shop/docs/users-and-access/password-reset/check/forgot_password.go#users-and-access/password-reset/request-check]{meta='title="admin/forgot_password.go"'}

On the first page, the check runs before Halogen looks for the account. On the second, it runs before Halogen checks the link.

Each page may also have [fields of its own](login.md#asking-for-something-else), whose type you name :rust[as `Data`]:go[in the brackets, as in `accounts.NewResetPassword[Captcha]()`]. The check receives their values. Don't name one `email`, or on the second page `password`, `password_confirmation` or `token`, because the panel uses these names.

## Listening for resets

Halogen dispatches `PasswordResetRequested` each time it accepts a request for a link, and `PasswordReset` once a password is saved. Both are in :rust[`halogen::events`]:go[the `halogen` package]. The first is dispatched for unknown addresses too, which helps you notice someone trying many of them. It isn't dispatched for an invalid form, a request that your own check refuses, or one over the limit.

## Available methods

These are the methods of the panel:

| Option | Rust | Go | Does |
|---|---|---|---|
| Password reset | `password_reset` | `PasswordReset` | Add the two pages and the link on the login page. |
| Pages of your own | `password_reset_pages` | `PasswordResetPages` | Use your own forms. |
| First address | `request_password_reset_route_slug` | `RequestPasswordResetRouteSlug` | Rename `forgot-password`. |
| Second address | `reset_password_route_slug` | `ResetPasswordRouteSlug` | Rename `reset-password`. |

A page of your own has these:

| Option | Rust | Go | Does |
|---|---|---|---|
| First page | `RequestPasswordReset` | `accounts.NewRequestPasswordReset` | Declare the page that asks for a link. |
| Second page | `ResetPassword` | `accounts.NewResetPassword` | Declare the page that sets the password. |
| Extra fields | `Data` | The type of the page | Name the type that holds your fields. |
| Form | `form` | `Form` | Arrange the fields. |
| Check | `authenticate` | `AuthenticateFunc` | Refuse a request first. |
