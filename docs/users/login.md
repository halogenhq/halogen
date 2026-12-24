---
title: Login
description: Change the login form, limit failed logins, or send guests to a login page of your own.
type: how-to
related:
  - users/registration
  - users/password-reset
  - users/multi-factor-authentication
  - users/social-login
  - reference/events
api:
  rust: halogen::accounts::Login
  go: halogenhq.dev/halogen/accounts.NewLogin
---

## Introduction

Every panel has a login page at `/login` under its own address, such as `/admin/login`. You don't have to turn anything on:

::include[../../rust/examples/shop/docs/users-and-access/src/index.rs#users-and-access/index/panel-access-2]{meta='title="src/admin/mod.rs" preview="A login form with an Email address field, a Password field with a button that reveals it, and a Remember me checkbox."'}

::include[../../go/examples/shop/docs/users-and-access/index/panel-access/admin/panel.go#users-and-access/index/panel-access-2]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/AdminPanelProvider.php#users-and-access/index/panel-access-2]{meta='title="app/Providers/AdminPanelProvider.php"'}

By default, a guest who asks for a page of the panel sees the login page first. Once logged in, they land on the page they asked for. You may also [open some pages to guests](authorization.md#guest-access).

If the login fails, the page answers "Your login details are wrong. Check them and try again." It keeps the address and empties the password. The message is the same for a wrong password, an unknown address and someone your [access rule](index.md#panel-access) refuses.

The form works before the page has finished loading its JavaScript. Password managers can fill it in, because its fields have the autocomplete values `username` and `current-password`.

:::rust
Links appear on the page as you add features. [Password Reset](password-reset.md) adds "Forgot password?", [Registration](registration.md) adds "Sign up", and [Social Login](social-login.md) adds a button for each provider.
:::

:::go
Links appear on the page as you add features. [Password Reset](password-reset.md) adds "Forgot password?", [Registration](registration.md) adds "Sign up", and [Social Login](social-login.md) adds a button for each provider.
:::

:::php
Links appear on the page as you add features. [Password Reset](password-reset.md) adds "Forgot password?", [Registration](registration.md) adds "Sign up", and [Social Login](social-login.md) adds a button for each provider.
:::

## Logging in with a username

By default, users log in with their email address. If your team uses something shorter, choose another column. Add it to your users table in a migration, as in :rust[`table.string("username").unique()`]:go[`table.String("username").Unique()`]:php[`$table->string('username')->unique()`], because each login must name one user.:go[ Your user model needs the field too, as in `Username string`.]

:rust[Mark its field with `#[auth(username)]` on your user model:]:go[Name it with the panel's `LoginField` method:]:php[Name it with the panel's `loginField` method:]

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/login-field]{meta='title="src/models/user.rs" preview="A login form with a Username field in place of the email address, a Password field and a Remember me checkbox."'}

::include[../../go/examples/shop/docs/users-and-access/login/field/panel.go#users-and-access/login/login-field]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/login/login-field]{meta='title="app/Providers/AdminPanelProvider.php"'}

The form then shows a "Username" field.:rust[ The attribute sets the model's `Authenticatable::LOGIN_FIELD`, which Halogen reads.]

:::go
If the rest of your application logs users in by that column too, also set `Username` on the `auth.Session` in `bootstrap/app.go`.
:::

:::php
A [registration page](registration.md) of the panel needs the field too, or your application doesn't start. The `make:halogen-user` command asks for the username of each user it creates.
:::

## Staying logged in

A user who checks "Remember me" stays logged in after they close the browser, for up to 400 days. You may shorten this where your application sets up its session:

:::rust
Call `remember_for` on `auth.session` in `src/app.rs`, as in `remember_for(30.days())`. The [Laravel docs](https://laravel.com/rust/docs/0.x/authentication) show the whole file.
:::

:::go
Set `RememberFor` on `auth.Session` in `bootstrap/app.go`, as in `RememberFor: 30 * 24 * time.Hour`. The [Laravel docs](https://laravel.com/go/docs/0.x/authentication) show the whole file.
:::

:::php
Set `remember` on your guard in `config/auth.php`, in minutes. For example, `'remember' => 43200` keeps a user logged in for 30 days.
:::

:rust[Remembering a user doesn't skip their [second factor](multi-factor-authentication.md). ]:go[Remembering a user doesn't skip their [second factor](multi-factor-authentication.md). ]To leave, they choose "Log out" in the user menu, which sends a `POST` request to `/admin/logout`.

## Hiding what is typed

A button in the password field shows the password as it is typed. If your team works at a shared counter, you may remove it using :rust[`without_revealable_passwords`]:go[`WithoutRevealablePasswords`]:php[`withoutRevealablePasswords`]:

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/without-revealable-passwords]{meta='title="src/admin/mod.rs" preview="The login form without the button that reveals the password."'}

::include[../../go/examples/shop/docs/users-and-access/login/revealable/panel.go#users-and-access/login/without-revealable-passwords]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/login/without-revealable-passwords]{meta='title="app/Providers/AdminPanelProvider.php"'}

The setting covers every password field that Halogen adds: login, registration, password reset and the password section of the profile.

## Limiting failed logins [#limit-failed-logins]

Halogen slows down anyone who guesses passwords. It counts failed logins in two ways, and each allows five a minute:

- For one login on one network. This limit is fixed. Capital letters, accents, and spaces before or after don't make it a different login.
- For one network, whatever the login. If your whole warehouse shares a connection, you may raise this one.

Use :rust[`login_rate_limit`]:go[`LoginRateLimit`]:php[`loginRateLimit`] to change the second limit. Here a network may fail ten times a minute:

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/login/limit/panel.go#users-and-access/login/1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Login/AdminPanelProvider.php#users-and-access/login/1]{meta='title="app/Providers/AdminPanelProvider.php"'}

Over the limit, the form says how many seconds are left. Even the right password has to wait. A successful login clears the count of that login, but the network keeps its own.:rust[ A refused [passkey](multi-factor-authentication.md) counts for the network alone, because it names no login. Failures on your application's own login page count for the login too, since Laravel limits them across the application.]:go[ A refused [passkey](multi-factor-authentication.md) counts for the network alone, because it names no login.]

A network is one IPv4 address, or one `/64` block of IPv6 addresses.

:::warning
Behind a load balancer, all your users may seem to share one address, and one of them can lock out the others. Tell your application which proxies to trust, so that :rust[`request.ip()`]:go[`r.IP()`]:php[`$request->ip()`] gives the address of the user.
:::

## Making every login take as long [#make-every-attempt-take-as-long]

Checking a password takes time. If unknown addresses were answered faster, a stranger could tell which ones have an account. To avoid this, an answer that depends on the password takes at least 500 milliseconds.

:::rust
If your server needs longer to check a password, raise the time using `timebox`:

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/2]{meta='title="src/admin/mod.rs"'}
:::

:::go
If your server needs longer to check a password, raise the time using `Timebox`:

::include[../../go/examples/shop/docs/users-and-access/login/timebox/panel.go#users-and-access/login/2]{meta='title="admin/panel.go"'}
:::

:::php
If your server needs longer to check a password, raise the time using `timebox`, in milliseconds:

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/login/2]{meta='title="app/Providers/AdminPanelProvider.php"'}
:::

:::rust
Choose a time longer than your slowest login. When a login overruns it, the panel answers as soon as it can and logs a warning. Your application doesn't start with less than one millisecond.
:::

:::go
Choose a time longer than your slowest login. When a login overruns it, the panel answers as soon as it can and logs a warning. Your application doesn't start with less than one millisecond.
:::

:::php
Choose a time longer than your slowest login. When a login overruns it, the panel answers as soon as it can. Your application doesn't start with less than one millisecond.
:::

:rust[The same time applies to logging in with a passkey and to asking for a [password reset link](password-reset.md). ]:go[The same time applies to logging in with a passkey and to asking for a [password reset link](password-reset.md). ]:php[The same time applies to logging in with a passkey and to asking for a [password reset link](password-reset.md). ]An attempt over the limit is answered right away, and so is a login form with a missing or invalid field.

## Changing the login form

You may add to the form, or arrange it your own way. :rust[Implement the `Login` trait, whose `form` method receives the panel's own fields as `LoginFields`.]:go[Create a page with `accounts.NewLogin` and build its form with the `Form` method, which receives the panel's own fields as `accounts.LoginFields`.]:php[Extend `Halogen\Accounts\Login`, whose `login`, `password` and `remember` methods give you the panel's own fields, and return the form you want.] This page starts with a notice for people who came here by mistake:

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/customize-auth-pages-1]{meta='title="src/admin/login.rs" preview="The login form under an information notice for the team of the shop, which says Ask an admin for an account."'}

::include[../../go/examples/shop/docs/users-and-access/login/customize-auth-pages/notice/login.go#users-and-access/login/customize-auth-pages-1]{meta='title="admin/login.go"'}

::include[../../php/examples/shop/docs/app/Users/Login/Notice/TeamLogin.php#users-and-access/login/customize-auth-pages-1]{meta='title="app/Admin/Pages/TeamLogin.php"'}

:rust[`type Data = ()` says that the form asks for nothing else. ]:go[The type `struct{}` says that the form asks for nothing else. ]Pass the page to your panel using the :rust[`login`]:go[`Login`]:php[`login`] method:

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/customize-auth-pages-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/login/customize-auth-pages/notice/panel.go#users-and-access/login/customize-auth-pages-2]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/login/customize-auth-pages-2]{meta='title="app/Providers/AdminPanelProvider.php"'}

You may also place the fields one by one. This form puts the address and the password in a section, with a hint about which address to use:

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/customize-auth-pages-3]{meta='title="src/admin/login.rs" preview="A section headed Your account with the Email address and Password fields, a line under the address saying The address your invitation went to, and Remember me below the section."'}

::include[../../go/examples/shop/docs/users-and-access/login/customize-auth-pages/arrange/login.go#users-and-access/login/customize-auth-pages-3]{meta='title="admin/login.go"'}

::include[../../php/examples/shop/docs/app/Users/Login/Arrange/TeamLogin.php#users-and-access/login/customize-auth-pages-3]{meta='title="app/Admin/Pages/TeamLogin.php"'}

Every form needs the login and the password. If one is missing, your application doesn't start and tells you which. You may leave out "Remember me". :rust[By default, the form has one column.]:go[By default, the form has one column.]:php[Give the form one column with `columns(1)`, since the page is narrow.]

### Asking for something else

Your form may hold fields of its own. :rust[Declare them in a type, then add them beside the panel's fields.]:go[Declare them in a type, then add them beside the panel's fields.]:php[Name each one with `$columns->input()`, beside the panel's fields.] Here each user confirms that the account is theirs, and :rust[`accepted`]:go[`Accepted`]:php[`accepted`] refuses the login until they check the box:

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/customize-auth-pages-5]{meta='title="src/admin/login.rs" preview="The login form with a second checkbox below Remember me, labelled I am using my own team account."'}

::include[../../go/examples/shop/docs/users-and-access/login/customize-auth-pages/acknowledge/login.go#users-and-access/login/customize-auth-pages-5]{meta='title="admin/login.go"'}

::include[../../php/examples/shop/docs/app/Users/Login/Acknowledge/TeamLogin.php#users-and-access/login/customize-auth-pages-5]{meta='title="app/Admin/Pages/TeamLogin.php"'}

Halogen validates your fields together with its own. Don't name a field `password`, `remember` or :rust[like the login column]:go[like the login column]:php[like the login column], because the panel uses these names.

### Checking the request first

You may refuse a login before Halogen looks at the password. Use :rust[the trait's `authenticate` method]:go[`AuthenticateFunc`]:php[the page's `authenticate` method] and :rust[return `InvalidInput`]:go[return a `*web.InputError`]:php[throw a `ValidationException`] with a message for a field. This store only accepts logins from its own two networks:

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/customize-auth-pages-4]{meta='title="src/admin/login.rs" preview="The login form after a login from elsewhere, with the message Log in from the office or the warehouse under the Email address field."'}

::include[../../go/examples/shop/docs/users-and-access/login/customize-auth-pages/network/login.go#users-and-access/login/customize-auth-pages-4]{meta='title="admin/login.go"'}

::include[../../php/examples/shop/docs/app/Users/Login/Network/TeamLogin.php#users-and-access/login/customize-auth-pages-4]{meta='title="app/Admin/Pages/TeamLogin.php"'}

This check runs once the fields are valid. :rust[Its first argument holds the values of your own fields.]:go[Its second argument holds the values of your own fields.]:php[Its request holds the values of your own fields.] Each refusal counts as a failed login.

If you need to change what the user typed, call :rust[`dehydrate_state_with`]:go[`DehydrateStateFunc`]:php[`dehydrateStateUsing`] on the login field. Halogen looks for the account with the changed value.

## Using your application's login page

Your application may already have a login page, or your company may use single sign-on. Turn off the panel's page using :rust[`without_login`]:go[`WithoutLogin`]:php[`withoutLogin`]:

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/without-login]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/login/own/panel.go#users-and-access/login/without-login]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/login/without-login]{meta='title="app/Providers/AdminPanelProvider.php"'}

Guests then go to the login page of your application. :rust[Mark its handler with `#[laravel::auth::page(login)]`, so that Halogen can find it.]:go[Name its route `login`, so that Halogen can find it.]:php[Name its route `login`, so that Halogen can find it.]

::::rust
When your page has checked who the user is, log them in. Then call `record_login` and send them back to the page they asked for:

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/record-login]{meta='title="src/http.rs"'}

`record_login` notes the time of the login. The panel uses it when a user without a password has to [confirm it's them](profile.md#what-counts-as-a-confirmation).

Your access rule, email verification and second factors still apply. A panel without its login page can't offer [social login](social-login.md) or passkeys on it.
::::

::::go
When your page has checked who the user is, log them in. Then call `accounts.RecordLogin` and send them back to the page they asked for:

::include[../../go/examples/shop/docs/users-and-access/login/own/enter.go#users-and-access/login/record-login]{meta='title="handlers/login.go"'}

`accounts.RecordLogin` notes the time of the login. The panel uses it when a user without a password has to [confirm it's them](profile.md#what-counts-as-a-confirmation).

Your access rule, email verification and second factors still apply. A panel without its login page can't offer [social login](social-login.md) or passkeys on it. You can't use `Login` and `WithoutLogin` on the same panel.
::::

:::php
When your page has checked who the user is, log them in with `Auth::login`. Then return `redirect()->intended('/admin')`, which sends them back to the page they asked for. Your access rule, [email verification](registration.md#email-verification) and second factors still apply. A panel without its login page can't offer [social login](social-login.md) or passkeys on it.
:::

## Listening for logins

:rust[Halogen dispatches an event when someone logs in or fails to, so you may keep a record or warn a user. You find them in `halogen::events`:]:go[Halogen dispatches an event when someone logs in or fails to, so you may keep a record or warn a user. You find them in the `halogen` package:]:php[The panel logs users in through your application's guard. You may keep a record or warn a user with Laravel's own events, which are in `Illuminate\Auth\Events`:]

:::rust
- `LoggedIn` after a login, once the user has passed any second factor. Its `remembered` field says whether "Remember me" brought the user back.
- `LoggedOut` after they leave.
- `LoginFailed` when the login form or a [social login](social-login.md) refuses someone.
- `Lockout` when one of these two is over a limit.

If a login ends on your application's [challenge page](multi-factor-authentication.md#logging-in-with-a-second-factor), listen for Laravel's `LoggedIn` instead.

Signing up also logs the user in, but dispatches [`Registered`](registration.md#testing-registration) instead of `LoggedIn`. The [events reference](../reference/events.md) lists what each one holds.
:::

:::go
- `LoggedIn` after a login, once the user has passed any second factor. Its `Remembered` field says whether "Remember me" brought the user back.
- `LoggedOut` after they leave.
- `LoginFailed` when the login form or a [social login](social-login.md) refuses someone.
- `Lockout` when one of these two is over a limit.

Signing up also logs the user in, but dispatches [`Registered`](registration.md#testing-registration) instead of `LoggedIn`. The [events reference](../reference/events.md) lists what each one holds.
:::

:::php
- `Login` after a login. Its `remember` property says whether the user checked "Remember me".
- `Logout` after they leave.
- `Failed` when the login form or a [social login](social-login.md) refuses someone.
- `Lockout` when one of these two is over a limit.
:::

## Available methods

These are the methods of the panel:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Login column | `#[auth(username)]` | `LoginField` | `loginField` | Choose the column users log in with. |
| Reveal button | `without_revealable_passwords` | `WithoutRevealablePasswords` | `withoutRevealablePasswords` | Remove the button that shows a password. |
| Network limit | `login_rate_limit` | `LoginRateLimit` | `loginRateLimit` | Set how many logins may fail from one network. |
| Answer time | `timebox` | `Timebox` | `timebox` | Set the least time a login takes. |
| Login page | `login` | `Login` | `login` | Use a form of your own. |
| Other login page | `without_login` | `WithoutLogin` | `withoutLogin` | Send guests to your application's page. |

A login page of your own has these:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Page | `Login` | `accounts.NewLogin` | `Login` | Declare the page. |
| Extra fields | `Data` | The type of `accounts.NewLogin` | `$columns->input()` | Declare fields of your own. |
| Form | `form` | `Form` | `form` | Arrange the fields. |
| Check | `authenticate` | `AuthenticateFunc` | `authenticate` | Refuse a login before the password is checked. |
| Login time | `record_login` | `accounts.RecordLogin` |  | Note a login of your application's page. |
