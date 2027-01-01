---
title: Multi-Factor Authentication
description: Ask your team for a second step at login, with an authenticator app, a code by email, a passkey or a provider of your own.
---

## Introduction

A password may leak. With multi-factor authentication (MFA or 2FA), logging in also takes something that only the user has, such as their phone.

You offer it by passing the factors to your panel's :rust[`multi_factor_authentication`]:go[`MultiFactorAuthentication`]:php[`multiFactorAuthentication`] method. In this example, the :rust[`app`]:go[`App`]:php[`app`] method lets each user turn on an authenticator app:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/turn-on]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/admin/panel.go#users-and-access/mfa/turn-on]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Factors/Snippets.php#users-and-access/mfa/turn-on]{meta='title="app/Providers/AdminPanelProvider.php"'}

Users turn a factor on from a section of their [profile](profile.md). A panel without a profile page can't offer one, so it fails to boot. :rust[It also does if two of your factors have the same ID.]:go[It also does if you offer no factor, or two with the same ID.]:php[It also does if you offer no factor. If two of your factors have the same ID, the panel's [test](../testing/index.md#starting-the-panel) fails, and the panel shows an error while `APP_DEBUG` is on.]

You may choose between three built-in factors, and offer more than one:

- **Authenticator app**: a code from an app on the user's phone.
- **Email code**: a code that the panel mails when it asks for it.
- **Passkey**: a fingerprint, a face or a security key.

## Preparing the user model

Halogen saves each user's factors in columns of your users table. Add the columns in a migration, for the factors that you offer:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/3]{meta='title="database/migrations/2026_12_10_015000_add_second_factors_to_users_table.rs"'}

::include[../../go/examples/shop/database/migrations/second_factors.go#users-and-access/mfa/3]{meta='title="database/migrations/second_factors.go"'}

::include[../../php/examples/shop/database/migrations/2026_12_10_015000_add_second_factors_to_users_table.php#users-and-access/mfa/3]{meta='title="database/migrations/2026_12_10_015000_add_second_factors_to_users_table.php"'}

Next, :rust[add the same columns to your user model:]:go[add the same columns to your user model:]:php[add the `MultiFactorAuthenticatable` trait to your user model:]

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/2]{meta='title="src/models/user.rs"'}

::include[../../go/examples/shop/models/user.go#users-and-access/mfa/2]{meta='title="models/user.go"'}

::include[../../php/examples/shop/docs/app/Users/Factors/User.php#users-and-access/mfa/2]{meta='title="app/Models/User.php"'}

:::rust
Each factor has a trait to derive. An app needs `HasAppAuthentication`, and its recovery codes need `HasAppAuthenticationRecovery`. Email codes need `HasEmailAuthentication`, and passkeys need `HasPasskeys`.
:::

The secret and the recovery codes are encrypted. :rust[Keep the `#[serde(skip)]` on these fields, so they never appear in a response.]:go[Keep the `json:"-"` on these fields, so they never appear in a response.]:php[The trait also hides them, so they never appear in a response.]

## Logging in with a second factor

Once a user turns a factor on, their password alone doesn't log them in. The panel sends them to a page that asks for the second step. If they turned on several factors, they may switch between them there.

The user has ten minutes to answer, and five tries per minute across all their factors. If they are already logged in elsewhere in your application, the panel still asks for the second step.

:::note
The page is at `{panel}/multi-factor-authentication/challenge`. A JSON request gets a `403` until the user has answered.
:::

:::rust
Your application may have [Laravel's own two-factor authentication](https://laravel.com/rust/docs/0.x/two-factor-authentication) too. After a password, a social login or a registration, a user answers one challenge and not two:

- If they turned on a factor of the panel, the panel asks for it.
- If they only turned on Laravel's, the panel sends them to your application's challenge page.

A user who [logs in with a passkey](#sign-in-with-a-passkey) skips both. If the panel requires a factor, Laravel's doesn't count as one.

In the handler that checks the code, call `halogen::accounts::record_login(&session, &user)` after `two_factor.challenge(..)`. Then return `Redirect::intended(..)`, which leads back to the panel. A panel that [logs out idle users](login.md#idle-timeout) or [limits how long a login lasts](login.md#login-lifetime) refuses a login that isn't recorded.
:::

:::go
Your application may have [Laravel's own two-factor authentication](https://laravel.com/go/docs/0.x/two-factor-authentication) too. After a password, a social login or a registration, a user answers one challenge and not two:

- If they turned on a factor of the panel, the panel asks for it.
- If they only turned on Laravel's, the panel sends them to your application's challenge page.

A user who [logs in with a passkey](#sign-in-with-a-passkey) skips both. If the panel requires a factor, Laravel's doesn't count as one.

In the handler that checks the code, call `accounts.RecordLogin(r, user)` after `auth.CompleteTwoFactorChallenge(..)`. Then return `auth.RedirectIntended(..)`, which leads back to the panel. A panel that [logs out idle users](login.md#idle-timeout) or [limits how long a login lasts](login.md#login-lifetime) refuses a login that isn't recorded.
:::

:::php
Your application may also have the [two-factor authentication of Laravel Fortify](https://laravel.com/docs/fortify#two-factor-authentication), as Laravel's starter kits do. After a password, a user answers one challenge and not two:

- If they turned on a factor of the panel, the panel asks for it.
- If they only turned on Fortify's, the panel sends them to your application's challenge page. The right code leads them back to the panel.

This needs Fortify's `twoFactorAuthentication` feature, and the same guard in `config/fortify.php` as your panel's.

Fortify only asks after a password. A user who logs in with a [passkey](#sign-in-with-a-passkey) or a [social account](social-login.md) isn't asked for its code, and it doesn't count if the panel requires a factor. If they need a second step after a social login too, [require a factor of the panel](#requiring-a-second-factor).
:::

## Requiring a second factor

By default, each user decides whether to turn a factor on. If everyone must have one, use the :rust[`required`]:go[`Required`]:php[`required`] method:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/required]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/admin/required.go#users-and-access/mfa/required]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Factors/Snippets.php#users-and-access/mfa/required]{meta='title="app/Providers/AdminPanelProvider.php"'}

A user without a factor may log in, but only sees a page that asks them to set one up. The page is at `{panel}/multi-factor-authentication/set-up`. The rest of the panel opens as soon as they finish.

### Requiring it for some users

You may ask only some of your users, such as the admins, using the :rust[`required_for`]:go[`RequiredFor`]:php[`requiredFor`] method. :rust[It takes a function that receives the user:]:go[It takes a function that receives the user:]:php[It takes the name of an ability, which you define as a [gate](authorization.md):]

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/admin/required_for.go#users-and-access/mfa/1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Factors/Snippets.php#users-and-access/mfa/1]{meta='title="app/Providers/AdminPanelProvider.php"'}

Everyone else may still turn a factor on themselves.

## Using an authenticator app

The app shows a six-digit code that changes every 30 seconds. To set it up, the user scans a QR code on their profile and types the first code. In case the phone's clock is a little off, Halogen also accepts the code just before and the one just after. A code works once, and using it ends the codes before it.

### Naming your panel in the app

The app lists your panel under its brand name. You may show another name using the :rust[`brand_name`]:go[`BrandName`]:php[`brandName`] method:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/brand-name]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/codes/brand_name.go#users-and-access/mfa/brand-name]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Factors/Snippets.php#users-and-access/mfa/brand-name]{meta='title="app/Providers/AdminPanelProvider.php"'}

### Giving recovery codes

A user who loses their phone may still log in with another factor, or with a recovery code. You may give out these codes using the :rust[`recoverable`]:go[`Recoverable`]:php[`recoverable`] method. Each code works once:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/codes/codes.go#users-and-access/mfa/4]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Factors/Snippets.php#users-and-access/mfa/4]{meta='title="app/Providers/AdminPanelProvider.php"'}

The user gets eight codes, unless you set another number using :rust[`recovery_code_count`]:go[`RecoveryCodeCount`, which must be at least one]:php[`recoveryCodeCount`, which must be at least one]. The panel shows them once, as the app is set up, with buttons to copy and download them.

A user may ask for a fresh set on their profile, and the old codes then stop working. To remove that button, use the :rust[`without_recovery_code_regeneration`]:go[`WithoutRecoveryCodeRegeneration`]:php[`withoutRecoveryCodeRegeneration`] method:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/without-recovery-code-regeneration]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/codes/recovery_codes.go#users-and-access/mfa/without-recovery-code-regeneration]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Factors/Snippets.php#users-and-access/mfa/without-recovery-code-regeneration]{meta='title="app/Providers/AdminPanelProvider.php"'}

## Sending codes by email

To mail a six-digit code, pass an :rust[`EmailAuthentication`]:go[`accounts.NewEmailAuthentication`]:php[`EmailAuthentication`] to the :rust[`email`]:go[`Email`]:php[`email`] method. A code lasts four minutes, and you may change that using :rust[`code_expiry`]:go[`CodeExpiry`, with at least one second]:php[`codeExpiry`, in seconds]:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/code-expiry]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/codes/email.go#users-and-access/mfa/code-expiry]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Factors/Snippets.php#users-and-access/mfa/code-expiry]{meta='title="app/Providers/AdminPanelProvider.php"'}

Halogen sends the code when the page that asks for it first opens. If the user has several factors, it waits until they choose this one. A reload doesn't send another.

:rust[Implement `From<&User> for Address`]:go[Add a `MailAddress` method to your user]:php[Your user needs Laravel's `Notifiable` trait. Add a `routeNotificationForMail` method] to choose where the code goes. The mail is queued, so make sure a [queue worker](../production/queues-and-files.md) is running.

A user may ask for another code. Halogen sends at most two per minute, counting the first one. Only the last code works, and only in the browser that asked for it.

## Offering passkeys

A passkey lets the user confirm with their fingerprint, their face or a security key. You may offer it using the :rust[`passkeys`]:go[`Passkeys`]:php[`passkeys`] method:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/passkeys]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/codes/passkeys.go#users-and-access/mfa/passkeys]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Factors/Snippets.php#users-and-access/mfa/passkeys]{meta='title="app/Providers/AdminPanelProvider.php"'}

Users may add several, such as one for their laptop and one for their phone, and give each a name. When the panel asks for a passkey, the user has five minutes and one try. After that, the page asks again.

Browsers only allow passkeys over HTTPS or on `localhost`. Set `APP_URL` to the address where your team opens the panel. :rust[Passkeys also need Halogen's `passkeys` feature, which is on by default.]:php[Passkeys also need a package:]

:::php
```shell
composer require web-auth/webauthn-lib
```
:::

:::warning
A passkey belongs to the host in `APP_URL`. If you move your panel to another host, the old passkeys stop working. The same happens if you rename the table of your users. Give your users another factor before you do either.
:::

### Logging in without a password [#sign-in-with-a-passkey]

You may also let users log in with a passkey alone, using the panel's :rust[`passkey_login`]:go[`PasskeyLogin`]:php[`passkeyLogin`] method:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/passkey-login]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/passkeylogin/panel.go#users-and-access/mfa/passkey-login]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Factors/Snippets.php#users-and-access/mfa/passkey-login]{meta='title="app/Providers/AdminPanelProvider.php"'}

The login page then has a **Log in with a passkey** button. The device already checks who the user is, so the panel asks for no password and no second step. The panel's [limit on failed logins](login.md#limit-failed-logins) still applies to the network.

This method needs passkeys and the panel's own login page. Password managers may find where users manage their passkeys at `/.well-known/passkey-endpoints`.

## Changing a factor

Before a user turns a factor on or off, or replaces their recovery codes, the panel asks them to [confirm who they are](profile.md). A JSON request without a recent confirmation gets a `423`.

If the panel requires a factor, a user who logged in recently may set up their first one without confirming. Recently means within the panel's [confirmation time](profile.md). :rust[If your application has its own login page, call `halogen::accounts::record_login(&session, &user)` after you log the user in, so that this login counts too.]:go[If your application has its own login page, call `accounts.RecordLogin(r, user)` after you log the user in, so that this login counts too.]:php[A login on your application's own page counts too, if it uses Laravel's `Auth`.]

## Writing your own factor

If your team uses another device or service, you may write a provider for it. In this example, some of the team carry a key fob that shows a code, and a service checks it. The shop saves the fob's number on the user, in a `key_fob_serial` column:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/custom-provider]{meta='title="src/admin/key_fobs.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/provider/key_fobs.go#users-and-access/mfa/custom-provider]{meta='title="admin/key_fobs.go"'}

::include[../../php/examples/shop/docs/app/Users/Factors/KeyFobs.php#users-and-access/mfa/custom-provider]{meta='title="app/Admin/KeyFobs.php"'}

When a user logs in, Halogen asks each provider whether they turned it on. If they turned on several, they only need to pass one. Every try counts toward the five per minute.

Here is what each method does:

| Rust | Go | PHP | Does |
|---|---|---|---|
| `id` | `ID` | `id` | Names the provider in URLs. Use a name in kebab case that no other factor has. |
| `label` | `Label` | `label` | Gives the name that the user reads. |
| `is_enabled` | `IsEnabled` | `isEnabled` | Says whether the user has turned this factor on. |
| `input` | `Input` | `codeLength` | :rust[Asks for a code of some length, or for a passkey.]:go[Asks for a code of some length, or for a passkey.]:php[Says how many characters a code has.] |
| `find_user` |  |  | Loads the user again while they aren't logged in yet. |
| `prepare` | `Prepare` | `sendCode` | Gets ready to ask, for example by sending a code. |
| `verify` | `Verify` | `verify` | Checks the answer. |
| `disable` | `Disable` |  | Turns the factor off and removes what it saved. |
| `actions` | `Actions` | `actions` | Adds buttons to the user's profile. |

:rust[If your provider sends a code, return `Prepared::CodeSent` from `prepare`.]:go[If your provider sends a code, return `accounts.Prepared{CodeSent: true}` from `Prepare`.]:php[If your provider sends a code, return `true` from `sendCode`.] The page then offers to send another. To make the user wait, :rust[return `Prepared::Throttled` with the seconds left]:go[return a `*rate.TooManyAttemptsError`]:php[throw a `TooManyRequestsHttpException` with the seconds left].

:::warning
Accept each code only once. If you save a code yourself, save it :rust[under the user, the panel and the session of the `Challenge`]:go[under the user, the panel and the session of the `accounts.Challenge`]:php[in the cache under `$challenge->key('key-fob')`, which belongs to one user, panel and session].
:::

### Managing the factor on the profile

Your provider may add buttons to the profile, such as one to set the factor up. :rust[Add them in its `actions` method.]:go[For this, give it an `Actions` method, which is the `accounts.MultiFactorAuthenticationProviderActions` interface.]:php[Return them from its `actions` method.] Each is a [panel action](../actions/index.md), and Halogen asks the user to confirm who they are before it runs:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/provider-action]{meta='title="src/admin/report_lost_fob.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/provider/report_lost_fob.go#users-and-access/mfa/provider-action]{meta='title="admin/report_lost_fob.go"'}

::include[../../php/examples/shop/docs/app/Users/Factors/ReportLostFob.php#users-and-access/mfa/provider-action]{meta='title="app/Admin/Actions/ReportLostFob.php"'}

A user only sees the actions that :rust[`authorize`]:go[`Authorize`]:php[its `ability`] allows. This means you may show **Set up** while the factor is off, and **Turn off** while it is on. For the code itself, use a [one-time code input](../forms/text-input.md), and check it before you save.

### Adding the factor to your panel

To offer your factor with the built-in ones, use the :rust[`provider`]:go[`Provider`]:php[`provider`] method:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/provider]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/provider/factors.go#users-and-access/mfa/provider]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Users/Factors/Snippets.php#users-and-access/mfa/provider]{meta='title="app/Providers/AdminPanelProvider.php"'}

:::rust
You may also add it to the panel itself, using `multi_factor_authentication_provider`. This is what a [plugin](../plugins/build-a-plugin.md) does, as it doesn't know which factors the panel offers:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/panel-provider]{meta='title="src/admin/mod.rs"'}
:::

:::go
You may also add it to the panel itself, using `MultiFactorAuthenticationProvider`. This is what a [plugin](../plugins/build-a-plugin.md) does, as it doesn't know which factors the panel offers:

::include[../../go/examples/shop/docs/users-and-access/mfa/provider/panel.go#users-and-access/mfa/panel-provider]{meta='title="admin/panel.go"'}
:::

## Asking for a code in your own pages

For an action of the panel, call :rust[`requires_password_confirmation`]:go[`RequiresPasswordConfirmation`]:php[`requiresPasswordConfirmation`] on it, as the [profile page](profile.md#password-confirmation) shows. Before the action runs, a dialog asks for the user's factor, or for their password if they have none. The user may choose another of their factors in the dialog, or use a recovery code.

:::rust
A page outside the panel may use the same factors. Tell the factor who is asked, on which page and in which session, using a `Challenge`. Here, the shop mails a code before it shows its bank details:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/ask-again]{meta='title="src/bank_details.rs"'}

The `attempt_challenge` function counts the try toward the panel's five per minute. Call it before you check the code.

The other factors have methods for this too:

| Factor | Method | Does |
|---|---|---|
| App | `generate_secret`, `url` | Make a secret, and the address behind its QR code. |
| App | `matching_step` | Check the first code, before you save the secret. |
| App | `verify_code`, `code_at` | Check a code, or make one in a test. |
| Recovery codes | `generate_recovery_codes`, `save_recovery_codes` | Make codes and save them. |
| Recovery codes | `verify_recovery_code`, `remaining_recovery_codes` | Use a code, or count what is left. |
| Passkey | `start_registration`, `finish_registration`, `remove` | Add a passkey, or remove one. |
| Passkey | `start_authentication`, `finish_authentication` | Ask a known user for a passkey. |
| Passkey | `start_login`, `finish_login` | Find the user by their passkey. |
:::

:::go
In other code that runs for a page of the panel, call `accounts.RequirePasswordConfirmation(ctx)` before the sensitive part, and return its error. It asks in the same way.
:::

:::php
For a page of your own outside the panel, use Laravel's [`password.confirm` middleware](https://laravel.com/docs/authentication#password-confirmation), which asks for the password.
:::

## Helping a user who lost their device

If a user has no phone and no recovery codes left, an admin has to clear their factors. :rust[You may do so with a function like this one:]:go[You may do so with a function like this one:]:php[This [record action](../actions/index.md) does so:]

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/5]{meta='title="src/admin/actions/reset_second_factors.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/reset/reset_second_factors.go#users-and-access/mfa/5]{meta='title="admin/reset_second_factors.go"'}

::include[../../php/examples/shop/docs/app/Users/Factors/ResetSecondFactors.php#users-and-access/mfa/5]{meta='title="app/Admin/Actions/ResetSecondFactors.php"'}

:rust[Call it from a [record action](../actions/index.md) that only admins may run. If you wrote a provider, call its `disable` method too.]:go[Call it from a [record action](../actions/index.md) that only admins may run. If you wrote a provider, call its `Disable` method too.]:php[Only let admins run it, using the `resetSecondFactors` method of your user's policy. If you wrote a provider, clear what it saved too.] The user then logs in with their password alone. If the panel requires a factor, they have to set one up again before they see anything else.

## Testing the login

In a test, you may go through the whole login by reading the code from the mail. If the login isn't what you test, you may say that the user already passed it:

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/mfa.rs#users-and-access/mfa/6]{meta='title="tests/multi_factor_authentication.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/tests/multi_factor_authentication_test.go#users-and-access/mfa/6]{meta='title="tests/multi_factor_authentication_test.go"'}

::include[../../php/examples/shop/tests/Samples/EmailedCodeTest.php#users-and-access/mfa/6]{meta='title="tests/Feature/MultiFactorAuthenticationTest.php"'}

## Available methods

These belong to the panel:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Factors | `multi_factor_authentication` | `MultiFactorAuthentication` | `multiFactorAuthentication` | Choose the factors to offer. |
| Passkey login | `passkey_login` | `PasskeyLogin` | `passkeyLogin` | Let users log in without a password. |
| One factor | `multi_factor_authentication_provider` | `MultiFactorAuthenticationProvider` |  | Add a factor beside the others. |

These belong to the factors that you pass:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Authenticator app | `app` | `App` | `app` | Offer codes from an app. |
| Email | `email` | `Email` | `email` | Offer codes by email. |
| Passkeys | `passkeys` | `Passkeys` | `passkeys` | Offer passkeys. |
| Your own | `provider` | `Provider` | `provider` | Offer a factor that you wrote. |
| Required | `required`, `required_for` | `Required`, `RequiredFor` | `required`, `requiredFor` | Ask everyone, or some users, to have one. |
| App's name | `brand_name` | `BrandName` | `brandName` | Name your panel in the app. |
| Recovery codes | `recoverable`, `recovery_code_count` | `Recoverable`, `RecoveryCodeCount` | `recoverable`, `recoveryCodeCount` | Give codes for a lost phone. |
| Fresh codes | `without_recovery_code_regeneration` | `WithoutRecoveryCodeRegeneration` | `withoutRecoveryCodeRegeneration` | Remove the button that replaces them. |
| Code's life | `code_expiry` | `CodeExpiry` | `codeExpiry` | Choose how long an emailed code lasts. |
