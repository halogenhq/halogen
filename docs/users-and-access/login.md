---
title: Login and account pages
description: Configure sign-in limits, arrange account forms, add request checks or send guests to the application's login.
type: how-to
related:
  - users-and-access
  - users-and-access/registration
  - users-and-access/mfa
  - test-and-deploy/test-actions
---

A guest opening a protected page goes to `{panel}/login` and returns to the intended page after signing in.

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/login/limit/panel.go#users-and-access/login/1]{meta='title="admin/panel.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Network limit | `login_rate_limit` | `LoginRateLimit` | Sets the limit on failed logins from one network. |
| Minimum duration | `timebox` | `Timebox` | Holds responses for 500 milliseconds by default. |
| Login path | `login_route_slug` | `LoginRouteSlug` | Replaces `login` with one segment such as `sign-in`. |
| Password display | `without_revealable_passwords` | `WithoutRevealablePasswords` | Removes the reveal button from built-in password inputs. |
| Login form | `login` | `Login` | Supplies the panel's login page. |
| Recovery forms | `password_reset_pages` | `PasswordResetPages` | Supplies both password reset pages. |
| Application login | `without_login` | `WithoutLogin` | Removes the panel's login page. |

## Keep a user signed in

:rust[The login uses `Authenticatable::LOGIN_FIELD`.]:go[The login uses `email` unless `LoginField` names another column.] The built-in form works before JavaScript loads. Password managers can use the `username` and `current-password` autocomplete tokens. After a failure it keeps the login and clears the password. Unknown users, wrong passwords and [denied admission](index.md#panel-access) give the same credential error.

**Remember me** lets the session guard restore the login for up to 400 days by default. Set :rust[`remember_for`]:go[`RememberFor`] on the guard to shorten that period. A remembered login still needs its [second factor](mfa.md). **Log out** posts to `{panel}/logout`.

The panel emits `LoginFailed`, `Lockout`, `LoggedIn` and `LoggedOut` in :rust[`halogen::events`]:go[`halogen`]. Check :rust[`LoggedIn::remembered`]:go[`LoggedIn.Remembered`] for a return by cookie.

## Limit failed logins

By default the panel allows five failures per minute from an IPv4 address or IPv6 `/64`. Behind a load balancer, configure trusted proxies so :rust[`request.ip()`]:go[`r.IP()`] reports the client address.

A separate fixed limit allows five failures per minute for one login on that network. Case and accents don't distinguish logins. A successful login clears the pair's failures and leaves the network count intact. A refused passkey counts against the network alone. Over either limit the form shows the wait immediately.

## Set a minimum response time [#make-every-attempt-take-as-long]

Use at least one millisecond. Choose a budget above the slowest password check including user queries. The same budget applies to passkey sign-in and [reset link requests](registration.md#password-reset). An attempt that overruns the budget finishes normally and logs a warning.

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/login/timebox/panel.go#users-and-access/login/2]{meta='title="admin/panel.go"'}

## Account pages [#customize-auth-pages]

Add a notice above the supplied login fields. With no extra input, use :rust[`Data = ()` on `halogen::auth::Login`]:go[`accounts.NewLogin[struct{}]()`].

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/customize-auth-pages-1]{meta='title="src/admin/login.rs"'}

::include[../../go/examples/shop/docs/users-and-access/login/customize-auth-pages/notice/login.go#users-and-access/login/customize-auth-pages-1]{meta='title="admin/login.go"'}

Register that page on the panel.

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/customize-auth-pages-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/login/customize-auth-pages/notice/panel.go#users-and-access/login/customize-auth-pages-2]{meta='title="admin/panel.go"'}

Arrange the supplied :rust[`LoginFields` in `form`]:go[`accounts.LoginFields` in `Form`]. Keep the login and password in the submitted form or boot fails. You can omit **Remember me**.

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/customize-auth-pages-3]{meta='title="src/admin/login.rs"'}

::include[../../go/examples/shop/docs/users-and-access/login/customize-auth-pages/arrange/login.go#users-and-access/login/customize-auth-pages-3]{meta='title="admin/login.go"'}

### Check the request before credentials

Use :rust[`authenticate`]:go[`AuthenticateFunc`] after validation to check the request. Return :rust[`InvalidInput`]:go[`*web.InputError`] to display an error beside a field. A refusal counts against both login limits. The submitted login after :rust[`dehydrate_state_with`]:go[`DehydrateStateFunc`] determines the account lookup.

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/customize-auth-pages-4]{meta='title="src/admin/login.rs"'}

::include[../../go/examples/shop/docs/users-and-access/login/customize-auth-pages/network/login.go#users-and-access/login/customize-auth-pages-4]{meta='title="admin/login.go"'}

For an acknowledgement, declare the extra input and require acceptance with :rust[`accepted`]:go[`Accepted`]. Give it a name distinct from the supplied fields.

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/customize-auth-pages-5]{meta='title="src/admin/login.rs"'}

::include[../../go/examples/shop/docs/users-and-access/login/customize-auth-pages/acknowledge/login.go#users-and-access/login/customize-auth-pages-5]{meta='title="admin/login.go"'}

### Replace the password reset pages

Use :rust[`RequestPasswordReset` and `ResetPassword`]:go[`accounts.NewRequestPasswordReset` and `accounts.NewResetPassword`]. Their request checks run before account lookup and token validation respectively. Both use email even when the login uses another column.

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/customize-auth-pages-6]{meta='title="src/admin/password_reset.rs"'}

::include[../../go/examples/shop/docs/users-and-access/login/customize-auth-pages/reset/password_reset.go#users-and-access/login/customize-auth-pages-6]{meta='title="admin/password_reset.go"'}

### Delegate login to the application

:::rust
Mark the application's login page with `#[laravel::auth::page(login)]`. After `auth.login(&user)`, call `halogen::auth::record_login(&session, &user)?` and redirect to the intended page.
:::

:::go
Name the application's login route `login`. After `auth.Login`, call `accounts.RecordLogin(r, user)` and use `auth.RedirectIntended`.
:::

This records the login for [identity confirmation](profile.md#what-counts-as-a-confirmation). The panel still checks admission and any configured email verification and second factors.
