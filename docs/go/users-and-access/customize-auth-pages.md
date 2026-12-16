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

A page of your own can show a notice, group the fields or ask one more question, while the panel keeps checking the [login](login.md) and the [password reset](password-reset.md). The first five samples each give Shop another version of one function, `TeamLogin`.

## Lay out the login form

`accounts.NewLogin[D]()` starts a login page, where `D` is the struct of the fields that you add, `struct{}` with none. `Form` takes a function that receives a pointer to your data and the panel's own fields, and returns the whole form. Here a [`Callout`](../layouts/content.md#callout) stands above them:

::include[../../../go/examples/shop/docs/users-and-access/customize-auth-pages/notice/login.go#users-and-access/customize-auth-pages/1]{meta='title="admin/login.go"'}

Give the page to the panel with `Login`:

::include[../../../go/examples/shop/docs/users-and-access/customize-auth-pages/notice/panel.go#users-and-access/customize-auth-pages/2]{meta='title="admin/panel.go"'}

The form has one column unless `Columns` sets more, and takes any [layout component](../layouts/compose.md). Credentials, panel access, the limits on failed logins and the timebox stay the panel's.

## Arrange the supplied fields

`accounts.LoginFields` holds `Login`, `Password` and `Remember`. Each is an ordinary field builder that already has its label, its autocomplete token and its rules, so you place it where you want and change only what differs. This page groups the credentials and says which address to use:

::include[../../../go/examples/shop/docs/users-and-access/customize-auth-pages/arrange/login.go#users-and-access/customize-auth-pages/3]{meta='title="admin/login.go"'}

`Remember` may be left out. The login and the password may not, and a page that doesn't submit one of them fails the boot:

```text
halogen: the admin panel's login page: its form doesn't submit the panel's password field, which the page can't do without: add it to what Form returns
```

The panel looks the account up by the value that the login field submits, after its `DehydrateStateFunc`, and counts failures against that same value.

## Check the request before credentials

`AuthenticateFunc` takes a function that receives the request and your data, after the form's rules pass and before the password is checked. This one accepts two addresses and refuses any other on the `email` field:

::include[../../../go/examples/shop/docs/users-and-access/customize-auth-pages/network/login.go#users-and-access/customize-auth-pages/4]{meta='title="admin/login.go"'}

A refusal counts as a failed login. Nobody is signed in yet, so write a message that doesn't say whether the account exists. `r.IP()` is the client's address only when the application [trusts its proxies](https://laravel.com/go/docs/0.x/middleware#trusting-proxies).

## Collect extra input

Declare the fields that you add as a struct with `json` tags, name it in `NewLogin`, and build each field from the pointer that `Form` receives:

::include[../../../go/examples/shop/docs/users-and-access/customize-auth-pages/acknowledge/login.go#users-and-access/customize-auth-pages/5]{meta='title="admin/login.go"'}

Your fields validate together with the panel's, so one answer names everything that is wrong. `AuthenticateFunc` receives the validated struct, which is where a captcha's token is checked.

A field of yours can't take a name that the page already uses: the login field's, `password` or `remember` here, and `email`, `password`, `password_confirmation` or `token` on the reset pages. The boot names the field to rename. The page has no model and no signed-in user, so `Unique`, form actions and `AfterStateUpdated` fail the boot as well. `UniqueIn` names its own column and works.

## Replace the password reset pages

`accounts.NewRequestPasswordReset[D]()` builds the page that asks for a link, and `accounts.NewResetPassword[D]()` the one that sets the new password. Both have the same `Form` and `AuthenticateFunc`, over the fields of their own page. `PasswordResetPages` turns the recovery on with the two:

::include[../../../go/examples/shop/docs/users-and-access/customize-auth-pages/reset/password_reset.go#users-and-access/customize-auth-pages/6]{meta='title="admin/password_reset.go"'}

Both forms carry the address as `email`, whatever the panel's `LoginField` is. On the page that sets the password it's read-only, and you may leave it out of the form.

On the first page, `AuthenticateFunc` runs before the account is looked up. On the second, it runs before the token is checked. Opening a link checks the token and the user's access, and doesn't run it.

## Delegate login to the application

When the application has a login page of its own, call `WithoutLogin`. The panel then sends guests to the route named `login`, and `auth.RedirectIntended` returns them to the page they asked for. [Social login](social-login.md) buttons show on the panel's login page, so the two can't be combined.

After `auth.Login`, the handler calls `accounts.RecordLogin(r, user)`. The panel reads that record where [a login counts as a confirmation](password-confirmation.md#what-counts-as-a-confirmation). Without it, a user who has no password can't confirm, and the set-up of a required second factor asks for the password again.

## See also

- Explanation: [Users and access](index.md)
- Reference: [Content components](../layouts/content.md)
- How-to: [Let users reset a password](password-reset.md)
- Testing: [Test account flows](../testing/accounts.md)
