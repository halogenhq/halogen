---
title: Login
description: Change the login form, log out idle users, limit failed logins, or send guests to a login page of your own.
---

## Introduction

Every panel has a login page at `/login` under its own address, such as `/admin/login`. You don't have to turn anything on:

::include[../../rust/examples/shop/docs/users-and-access/src/index.rs#users-and-access/index/panel-access-2]{meta='title="src/admin/mod.rs" preview="A login form with an Email address field, a Password field with a button that reveals it, and a Remember me checkbox."'}

::include[../../go/examples/shop/docs/users-and-access/index/panel-access/admin/panel.go#users-and-access/index/panel-access-2]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/AdminPanelProvider.php#users-and-access/index/panel-access-2]{meta='title="app/Providers/AdminPanelProvider.php"'}

A guest who asks for a page of the panel sees the login page first. Once logged in, they land on the page they asked for. You may also [open some pages to guests](authorization.md#guest-access).

If the login fails, the form answers "Your login details are wrong. Check them and try again." The message is the same for a wrong password, an unknown address and someone whom your [access rule](index.md#panel-access) refuses. While `APP_DEBUG` is on, the form says so when the password is right and only your rule refuses the user.

Password managers can fill in the form, and it works before the page's JavaScript has loaded.

As you add features, their links appear on the page. [Password Reset](password-reset.md) adds "Forgot password?", [Registration](registration.md) adds "Sign up", and [Social Login](social-login.md) adds a button for each provider.

## Logging in with a username

By default, users log in with their email address. If your team uses something shorter, choose another column. Each login must name one user, so make the column unique in its migration, as in :rust[`table.string("username").unique()`]:go[`table.String("username").Unique()`]:php[`$table->string('username')->unique()`].:go[ Your user model needs the field too, as in `Username string`.]

:rust[Mark its field with `#[auth(username)]` on your user model:]:go[Name it with the panel's `LoginField` method:]:php[Name it with the panel's `loginField` method:]

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/login-field]{meta='title="src/models/user.rs" preview="A login form with a Username field in place of the email address, a Password field and a Remember me checkbox."'}

::include[../../go/examples/shop/docs/users-and-access/login/field/panel.go#users-and-access/login/login-field]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/login/login-field]{meta='title="app/Providers/AdminPanelProvider.php"'}

The form then shows a "Username" field.

:::go
If the rest of your application logs users in by that column too, also set `Username` on the `auth.Session` in `bootstrap/app.go`.
:::

:::php
If your panel has a [registration page](registration.md), add the field there too. Without it, the panel's [test](../testing/index.md#starting-the-panel) fails, and the panel shows an error while `APP_DEBUG` is on. The `make:halogen-user` command asks for the username of each user it creates.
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

"Remember me" doesn't skip the user's [second factor](multi-factor-authentication.md) when they come back.

To leave, a user chooses "Log out" in the user menu, which sends a `POST` request to `/admin/logout`.

## Logging out idle users [#idle-timeout]

Someone may leave their desk with the panel open. You may log out a user who hasn't done anything for a while using the :rust[`idle_timeout`]:go[`IdleTimeout`]:php[`idleTimeout`, in seconds,] method:

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/idle-timeout]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/login/idle/panel.go#users-and-access/login/idle-timeout]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/login/idle-timeout]{meta='title="app/Providers/AdminPanelProvider.php"'}

One minute before the end, a dialog asks "Still there?" and counts down the seconds. The user may stay logged in or log out. If they do nothing, the panel shows its login page, which says why. Their other devices stay logged in.

Opening a page, saving, searching, typing and moving the pointer all count as activity. What a page loads by itself doesn't, such as the bell or a widget that refreshes. A user with several tabs stays logged in as long as they work in one of them.

The browser reports typing at most once a minute, so a login can end up to a minute after the limit.

:::warning
The logout drops what the user hasn't saved, since the record must not stay on the screen. The dialog says so. A form that [saves by itself](../forms/drafts-and-autosave.md) keeps what it saved.
:::

### Choosing a limit

By default, a panel has no limit of its own, and only [`SESSION_LIFETIME`](../production/deployment.md#sharing-sessions-between-servers) ends a login. These are common recommendations:

| Source | Limit |
|---|---|
| [OWASP](https://cheatsheetseries.owasp.org/cheatsheets/Session_Management_Cheat_Sheet.html#session-expiration), for an application where much is at stake | 2 to 5 minutes |
| OWASP, for one with a low risk | 15 to 30 minutes |
| [NIST SP 800-63B](https://pages.nist.gov/800-63-4/sp800-63b.html), for a login with two factors (AAL2) | 1 hour at most |
| NIST SP 800-63B, for its highest level (AAL3) | 15 minutes at most |

The limit is at least two minutes, and at most `SESSION_LIFETIME`, which would end the login first. :rust[Your application doesn't start with another one.]:go[Your application doesn't start with another one.]:php[With another one, the panel shows an error.]

### What else a limit changes

- The login form has no "Remember me", which would undo the limit. A user whom only that checkbox brings back logs in again.
- When you turn the limit on, the users who are logged in may have to log in once more.
- The next person at the computer may be someone else, so the login after an idle logout opens the panel's first page and not the page that was left.
- Your panels share a login. Work in one of them counts for the others, and each has its own limit. The other pages of your application don't count, and their login ends with the panel's.
- [Access tokens](../ai-and-api/access-tokens.md) and connected apps keep working.

:::rust
If users log in on [a page of your application](#using-your-applications-login-page), call `record_login` there. The limit counts from it, and the panel refuses a login that isn't recorded.
:::

:::go
If users log in on [a page of your application](#using-your-applications-login-page), call `accounts.RecordLogin` there. The limit counts from it, and the panel refuses a login that isn't recorded.
:::

Halogen dispatches `LoggedOutForInactivity` when the browser of such a user next opens a page. A browser that never comes back sends none.

## Limiting how long a login lasts [#login-lifetime]

Someone who works all day is never idle, so their login doesn't end. You may end every login after a set time, however busy the user is, using the :rust[`login_lifetime`]:go[`LoginLifetime`]:php[`loginLifetime`, in seconds,] method:

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/login-lifetime]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/login/lifetime/panel.go#users-and-access/login/login-lifetime]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/login/login-lifetime]{meta='title="app/Providers/AdminPanelProvider.php"'}

One minute before the end, a dialog says that the login is about to end. The user may close it, save their work and log in again. The login page says why they were logged out.

The time counts from the login, and nothing moves it, not even [confirming a password](profile.md#what-counts-as-a-confirmation). The limit is at least two minutes. It may be longer than `SESSION_LIFETIME`, which only ends a login that nobody uses. These are common recommendations:

| Source | Limit |
|---|---|
| [OWASP](https://cheatsheetseries.owasp.org/cheatsheets/Session_Management_Cheat_Sheet.html#session-expiration), for an application that someone uses all day at work | 4 to 8 hours |
| [NIST SP 800-63B](https://pages.nist.gov/800-63-4/sp800-63b.html), for a login with two factors (AAL2) | 24 hours at most |
| NIST SP 800-63B, for its highest level (AAL3) | 12 hours at most |

A panel may have both limits. Like the idle one, this limit [takes "Remember me" away](#what-else-a-limit-changes), and the next login opens the panel's first page. Halogen dispatches `LoginExpired` when the browser of such a user next opens a page.

## Hiding what is typed

A button in the password field shows the password as it is typed. If your team works at a shared counter, you may remove it using :rust[`without_revealable_passwords`]:go[`WithoutRevealablePasswords`]:php[`withoutRevealablePasswords`]:

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/without-revealable-passwords]{meta='title="src/admin/mod.rs" preview="The login form without the button that reveals the password."'}

::include[../../go/examples/shop/docs/users-and-access/login/revealable/panel.go#users-and-access/login/without-revealable-passwords]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/login/without-revealable-passwords]{meta='title="app/Providers/AdminPanelProvider.php"'}

This covers every password field that Halogen adds: on the login, registration and password reset pages, and in the password section of the profile.

## Limiting failed logins [#limit-failed-logins]

Halogen slows down anyone who guesses passwords. It counts failed logins in two ways, and allows five a minute for each:

- **One login from one network.** You can't change this limit. Capital letters, accents, and spaces before or after don't make it a different login.
- **One network, whatever the login.** If your whole warehouse shares a connection, you may raise this one.

A network is one IPv4 address, or one `/64` block of IPv6 addresses.

Use :rust[`login_rate_limit`]:go[`LoginRateLimit`]:php[`loginRateLimit`] to change the second limit. Here a network may fail ten times a minute:

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/login/limit/panel.go#users-and-access/login/1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Login/AdminPanelProvider.php#users-and-access/login/1]{meta='title="app/Providers/AdminPanelProvider.php"'}

Over the limit, the form says how many seconds to wait, and even the right password is refused until then. A successful login clears the count of that login, and leaves the failures of the network.:rust[ A refused [passkey](multi-factor-authentication.md) only counts for the network, because it names no login. A failure on your application's own login page counts for the login too, because Laravel limits logins across the application.]:go[ A refused [passkey](multi-factor-authentication.md) only counts for the network, because it names no login. A failure on your application's own login page counts for the login too, because Laravel limits logins across the application.]:php[ A refused [passkey](multi-factor-authentication.md) only counts for the network, because it names no login.]

:::warning
Behind a load balancer, all your users may seem to share one address, and one of them can lock out the others. Tell your application which proxies to trust, so that :rust[`request.ip()`]:go[`r.IP()`]:php[`$request->ip()`] gives the address of the user.
:::

## Making every login take as long [#make-every-attempt-take-as-long]

Checking a password takes time. If the panel answered faster for an unknown address, a stranger could tell which ones have an account. This is why an answer that depends on the account takes at least 500 milliseconds.

If your server needs longer to check a password, raise the time using :rust[`timebox`]:go[`Timebox`]:php[`timebox`, in milliseconds]:

:::rust
::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/2]{meta='title="src/admin/mod.rs"'}
:::

:::go
::include[../../go/examples/shop/docs/users-and-access/login/timebox/panel.go#users-and-access/login/2]{meta='title="admin/panel.go"'}
:::

:::php
::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/login/2]{meta='title="app/Providers/AdminPanelProvider.php"'}
:::

Choose a time longer than your slowest login. A login that takes longer is answered as soon as it is ready:rust[, and logs a warning]:go[, and logs a warning]. :rust[Your application doesn't start with less than one millisecond.]:go[Your application doesn't start with less than one millisecond.]:php[With less than one millisecond, the method throws an exception.]

The same time applies to logging in with a passkey and to asking for a [password reset link](password-reset.md).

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

Every form needs the login and the password. If one is missing, :rust[your application doesn't start]:go[your application doesn't start]:php[the panel's [test](../testing/index.md#starting-the-panel) fails, and the panel shows an error while `APP_DEBUG` is on]. The message says which. You may leave out "Remember me". :rust[By default, the form has one column.]:go[By default, the form has one column.]:php[Give the form one column with `columns(1)`, since the page is narrow.]

### Asking for something else

You may also ask for something of your own. :rust[Declare your fields in a type, then add them beside the panel's fields.]:go[Declare your fields in a type, then add them beside the panel's fields.]:php[Name each field with `$columns->input()`, beside the panel's fields.] Here each user confirms that the account is theirs, and :rust[`accepted`]:go[`Accepted`]:php[`accepted`] refuses the login until they check the box:

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/customize-auth-pages-5]{meta='title="src/admin/login.rs" preview="The login form with a second checkbox below Remember me, labelled I am using my own team account."'}

::include[../../go/examples/shop/docs/users-and-access/login/customize-auth-pages/acknowledge/login.go#users-and-access/login/customize-auth-pages-5]{meta='title="admin/login.go"'}

::include[../../php/examples/shop/docs/app/Users/Login/Acknowledge/TeamLogin.php#users-and-access/login/customize-auth-pages-5]{meta='title="app/Admin/Pages/TeamLogin.php"'}

Don't name a field `password`, `remember` or like the login column, because the panel uses these names.

### Checking the request first

You may refuse a login before Halogen looks at the password. Use :rust[the trait's `authenticate` method]:go[`AuthenticateFunc`]:php[the page's `authenticate` method] and :rust[return `InvalidInput`]:go[return a `*web.InputError`]:php[throw a `ValidationException`] with a message for a field. This store only accepts logins from its own two networks:

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/customize-auth-pages-4]{meta='title="src/admin/login.rs" preview="The login form after a login from elsewhere, with the message Log in from the office or the warehouse under the Email address field."'}

::include[../../go/examples/shop/docs/users-and-access/login/customize-auth-pages/network/login.go#users-and-access/login/customize-auth-pages-4]{meta='title="admin/login.go"'}

::include[../../php/examples/shop/docs/app/Users/Login/Network/TeamLogin.php#users-and-access/login/customize-auth-pages-4]{meta='title="app/Admin/Pages/TeamLogin.php"'}

This check runs once the fields are valid. :rust[Its first argument holds the values of your own fields.]:go[Its second argument holds the values of your own fields.]:php[Read the values of your own fields from the request.] Each refusal counts as a failed login.

### Ignoring capitals in the address [#lowercase-login]

Halogen looks for the address as the user typed it. On PostgreSQL and SQLite, `Ana@Example.com` doesn't find an account that you saved as `ana@example.com`. If you save every address in lowercase, turn what the user types into lowercase too, using :rust[`dehydrate_state_with`]:go[`DehydrateStateFunc`]:php[`dehydrateStateUsing`] on the login field:

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/lowercase]{meta='title="src/admin/login.rs"'}

::include[../../go/examples/shop/docs/users-and-access/login/customize-auth-pages/lowercase/login.go#users-and-access/login/lowercase]{meta='title="admin/login.go"'}

::include[../../php/examples/shop/docs/app/Users/Login/Lowercase/TeamLogin.php#users-and-access/login/lowercase]{meta='title="app/Admin/Pages/TeamLogin.php"'}

Halogen looks for the account with the changed value. Check your users table first, because an account that you saved with capitals can't log in through this form. If your panel [resets passwords](password-reset.md#changing-the-forms), change the address in the form that asks for a link in the same way.

## Logging in without a password

If your team logs in with a [social login](social-login.md) or a [passkey](multi-factor-authentication.md#sign-in-with-a-passkey), you may leave out the password form using the :rust[`without_password_login`]:go[`WithoutPasswordLogin`]:php[`withoutPasswordLogin`] method:

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/without-password-login]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/login/passwordless/panel.go#users-and-access/login/without-password-login]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/login/without-password-login]{meta='title="app/Providers/AdminPanelProvider.php"'}

The login page then only shows the other buttons, and the server refuses a password that someone sends anyway. This changes four other things:

- The [profile](profile.md) has no section to change the password.
- When the panel asks a user to [confirm it's them](profile.md#what-counts-as-a-confirmation), they use their second factor. Without one, they log in again. This also applies before they delete their account or change their email address.
- A form that [asks for the current password](profile.md#asking-for-the-current-password) leaves that field out, and asks for the same confirmation.
- If the page has no button to show, such as while the keys of the provider are missing, it tells the user to ask an administrator.

The panel can't have a [registration page](registration.md) or a [password reset](password-reset.md), because both ask for a password. It also needs its own login page, without a form of yours, and at least one other way to log in. If one of these is wrong, :rust[your application doesn't start]:go[your application doesn't start]:php[the panel shows an error], and the message says what to remove.

:::warning
Your panel shares its users and sessions with the rest of your application. A user who logs in with a password on another page of it is logged in to the panel too, and so is one who logs in to another panel. Turn off the password there as well.
:::

:::php
[Laravel Fortify](https://laravel.com/docs/13.x/fortify) has a login route of its own, even if you don't show a form for it.
:::

The page about [company login](company-login.md) shows a whole setup, with a way in for the day your provider is down.

## Using your application's login page

Your application may already have a login page of its own. Turn off the panel's page using :rust[`without_login`]:go[`WithoutLogin`]:php[`withoutLogin`]:

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/without-login]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/login/own/panel.go#users-and-access/login/without-login]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Snippets.php#users-and-access/login/without-login]{meta='title="app/Providers/AdminPanelProvider.php"'}

Guests then go to the login page of your application. :rust[Mark its handler with `#[laravel::auth::page(login)]`, so that Halogen can find it.]:go[Name its route `login`, so that Halogen can find it.]:php[Name its route `login`, so that Halogen can find it.]

::::rust
When your page has checked who the user is, log them in. Then call `record_login` and send them back to the page they asked for:

::include[../../rust/examples/shop/docs/users-and-access/src/login.rs#users-and-access/login/record-login]{meta='title="src/http.rs"'}

`record_login` notes the time of the login. A panel that [logs out idle users](#idle-timeout) or [limits how long a login lasts](#login-lifetime) only lets in a login with that time. A user without a password needs it too, when the panel asks them to [confirm it's them](profile.md#what-counts-as-a-confirmation).

If your application has [Laravel's two-factor authentication](https://laravel.com/rust/docs/0.x/two-factor-authentication), write `auth.login(&user).with_two_factor().await?` instead. A user who turned it on is then asked for their code.
::::

::::go
When your page has checked who the user is, log them in. Then call `accounts.RecordLogin` and send them back to the page they asked for:

::include[../../go/examples/shop/docs/users-and-access/login/own/enter.go#users-and-access/login/record-login]{meta='title="handlers/login.go"'}

`accounts.RecordLogin` notes the time of the login. A panel that [logs out idle users](#idle-timeout) or [limits how long a login lasts](#login-lifetime) only lets in a login with that time. A user without a password needs it too, when the panel asks them to [confirm it's them](profile.md#what-counts-as-a-confirmation).

If your application has [Laravel's two-factor authentication](https://laravel.com/go/docs/0.x/two-factor-authentication), call `auth.LoginWithTwoFactor` instead of `auth.Login`. A user who turned it on is then asked for their code.

You can't use `Login` and `WithoutLogin` on the same panel.
::::

:::php
When your page has checked who the user is, log them in with `Auth::login`. Then return `redirect()->intended('/admin')`, which sends them back to the page they asked for.

The panel's own form checks the password with your user provider, and looks the user up by the column of `loginField`. A provider that asks a directory, such as LdapRecord's, needs the directory's name for that field, so log those users in on your page.
:::

If your application doesn't log users in to Laravel's session, [give the panel your own guard](index.md#using-another-guard) too.

The [activity log](../resources/activity-log.md#logins) has the logins of your page too, each written when the user opens the panel.

Your access rule, [email verification](registration.md#email-verification) and second factors still apply. [Social login](social-login.md) and logging in with a passkey need the panel's own login page.

## Listening for logins

You may keep a record of logins, or warn a user about one, by listening for an event. :rust[Halogen's own are in `halogen::events`:]:go[Halogen's own are in the `halogen` package:]:php[The panel logs users in through your application's guard, so you listen for Laravel's own, in `Illuminate\Auth\Events`:]

:::rust
- `LoggedIn` after a login, once the user has passed any second factor. Its `remembered` field says whether "Remember me" brought the user back. If they logged in [on a page of your application](#using-your-applications-login-page), it comes when they first open a panel.
- `LoggedOut` after they leave.
- `LoggedOutForInactivity` after the panel [logged out an idle user](#idle-timeout), and `LoginExpired` after it ended [a login that lasted too long](#login-lifetime).
- `LoginFailed` when the login form or a [social login](social-login.md) refuses someone.
- `Lockout` when one of these two is over a limit.

Signing up also logs the user in, but dispatches [`Registered`](registration.md#testing-registration) instead of `LoggedIn`. The [events reference](../reference/events.md) lists what each one holds.
:::

:::go
- `LoggedIn` after a login, once the user has passed any second factor. Its `Remembered` field says whether "Remember me" brought the user back. If they logged in [on a page of your application](#using-your-applications-login-page), it comes when they first open a panel.
- `LoggedOut` after they leave.
- `LoggedOutForInactivity` after the panel [logged out an idle user](#idle-timeout), and `LoginExpired` after it ended [a login that lasted too long](#login-lifetime).
- `LoginFailed` when the login form or a [social login](social-login.md) refuses someone.
- `Lockout` when one of these two is over a limit.

Signing up also logs the user in, but dispatches [`Registered`](registration.md#testing-registration) instead of `LoggedIn`. The [events reference](../reference/events.md) lists what each one holds.
:::

:::php
- `Login` after a login, once the user has passed any second factor. Its `remember` property says whether the user checked "Remember me".
- `Logout` after they leave.
- `Failed` when the login form or a [social login](social-login.md) refuses someone.
- `Lockout` when one of these two is over a limit.

Halogen adds two in `Halogen\Events`: `LoggedOutForInactivity` after the panel [logged out an idle user](#idle-timeout), and `LoginExpired` after it ended [a login that lasted too long](#login-lifetime).
:::

## Available methods

These are the methods of the panel:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Login column | `#[auth(username)]` | `LoginField` | `loginField` | Choose the column users log in with. |
| Idle logout | `idle_timeout` | `IdleTimeout` | `idleTimeout` | Log out a user who does nothing for this long. |
| Login lifetime | `login_lifetime` | `LoginLifetime` | `loginLifetime` | End a login after this long. |
| Reveal button | `without_revealable_passwords` | `WithoutRevealablePasswords` | `withoutRevealablePasswords` | Remove the button that shows a password. |
| Network limit | `login_rate_limit` | `LoginRateLimit` | `loginRateLimit` | Set how many logins may fail from one network. |
| Answer time | `timebox` | `Timebox` | `timebox` | Set the least time a login takes. |
| Login page | `login` | `Login` | `login` | Use a form of your own. |
| No password | `without_password_login` | `WithoutPasswordLogin` | `withoutPasswordLogin` | Leave out the password form. |
| Other login page | `without_login` | `WithoutLogin` | `withoutLogin` | Send guests to your application's page. |

A login page of your own has these:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Page | `Login` | `accounts.NewLogin` | `Login` | Declare the page. |
| Extra fields | `Data` | The type of `accounts.NewLogin` | `$columns->input()` | Declare fields of your own. |
| Form | `form` | `Form` | `form` | Arrange the fields. |
| Check | `authenticate` | `AuthenticateFunc` | `authenticate` | Refuse a login before the password is checked. |
| Login time | `record_login` | `accounts.RecordLogin` |  | Note a login of your application's page. |
