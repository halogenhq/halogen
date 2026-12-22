---
title: Multi-Factor Authentication
description: Ask your team for a second step at login, with an authenticator app, a code by email, a passkey or a provider of your own.
type: how-to
related:
  - users/profile
  - users/login
  - users/social-login
  - testing/actions-and-accounts
---

## Introduction

A password may leak. With multi-factor authentication, logging in also takes something that only the user has, such as their phone.

You may offer it by passing the factors to your panel's :rust[`multi_factor_authentication`]:go[`MultiFactorAuthentication`] method. In this example, the :rust[`app`]:go[`App`] method lets each user turn on an authenticator app:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/turn-on]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/admin/panel.go#users-and-access/mfa/turn-on]{meta='title="admin/panel.go"'}

Users turn a factor on from a section of their [profile](profile.md). A panel without a profile page can't offer one, so it fails to boot. :rust[It also does if two of your factors have the same ID.]:go[It also does if you offer no factor, or two with the same ID.]

You may choose between three built-in factors, and offer more than one:

- **Authenticator app**: a code from an app on the user's phone.
- **Email code**: a code that the panel mails when it asks for it.
- **Passkey**: a fingerprint, a face or a security key.

## Preparing the user model

Halogen saves each user's factors in columns of your users table. Add the columns with a migration, for the factors that you offer:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/3]{meta='title="database/migrations/2026_12_10_015000_add_second_factors_to_users_table.rs"'}

::include[../../go/examples/shop/database/migrations/second_factors.go#users-and-access/mfa/3]{meta='title="database/migrations/second_factors.go"'}

Next, add the same columns to your user model:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/2]{meta='title="src/models/user.rs"'}

::include[../../go/examples/shop/models/user.go#users-and-access/mfa/2]{meta='title="models/user.go"'}

:::rust
Each factor has a trait to derive. An app needs `HasAppAuthentication`, and its recovery codes need `HasAppAuthenticationRecovery`. Email codes need `HasEmailAuthentication`, and passkeys need `HasPasskeys`.
:::

The secret and the recovery codes are encrypted. Keep the :rust[`#[serde(skip)]`]:go[`json:"-"`] on these fields, so they never appear in a response.

## Logging in with a second factor

Once a user turns a factor on, their password alone doesn't log them in. The panel sends them to a page that asks for the second step. If they turned on several factors, they may switch between them there.

The user has ten minutes to answer, and five tries per minute across all their factors. If they are already logged in elsewhere in your application, the panel still asks for the second step.

:::note
The page is at `{panel}/multi-factor-authentication/challenge`. A JSON request gets a `403` until the user has answered.
:::

## Requiring a second factor

By default, each user decides whether to turn a factor on. If everyone must have one, use the :rust[`required`]:go[`Required`] method:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/required]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/admin/required.go#users-and-access/mfa/required]{meta='title="admin/panel.go"'}

A user without a factor may log in, but only sees a page that asks them to set one up. The page is at `{panel}/multi-factor-authentication/set-up`. The rest of the panel opens as soon as they finish.

### Requiring it for some users

You may ask only some of your users, such as the admins, using the :rust[`required_for`]:go[`RequiredFor`] method. It takes a function that receives the user:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/admin/required_for.go#users-and-access/mfa/1]{meta='title="admin/panel.go"'}

Everyone else may still turn a factor on themselves.

## Using an authenticator app

The app shows a six-digit code that changes every 30 seconds. To set it up, the user scans a QR code on their profile and types the first code. Halogen also accepts the code just before and just after, in case the phone's clock is a little off. A code works once, and so do the codes before it.

### Naming your panel in the app

The app lists your panel under its brand name. You may show another name using the :rust[`brand_name`]:go[`BrandName`] method:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/brand-name]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/codes/brand_name.go#users-and-access/mfa/brand-name]{meta='title="admin/panel.go"'}

### Giving recovery codes

If users lose their phone, they may log in with another factor or with a recovery code. You may give out these codes using the :rust[`recoverable`]:go[`Recoverable`] method. Each code works once:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/codes/codes.go#users-and-access/mfa/4]{meta='title="admin/panel.go"'}

The user gets eight codes, unless you set another number using :rust[`recovery_code_count`]:go[`RecoveryCodeCount`, which must be at least one]. The panel shows them once, as the app is set up, with buttons to copy and download them.

A user may ask for a fresh set on their profile, and the old codes then stop working. To remove that button, use the :rust[`without_recovery_code_regeneration`]:go[`WithoutRecoveryCodeRegeneration`] method:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/without-recovery-code-regeneration]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/codes/recovery_codes.go#users-and-access/mfa/without-recovery-code-regeneration]{meta='title="admin/panel.go"'}

## Sending codes by email

To mail a six-digit code, pass an :rust[`EmailAuthentication`]:go[`accounts.NewEmailAuthentication`] to the :rust[`email`]:go[`Email`] method. A code lasts four minutes, and you may change that using :rust[`code_expiry`]:go[`CodeExpiry`, with at least one second]:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/code-expiry]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/codes/email.go#users-and-access/mfa/code-expiry]{meta='title="admin/panel.go"'}

Halogen sends the code when the page that asks for it first opens. If the user has several factors, it waits until they choose this one. A reload doesn't send another.

:rust[Implement `From<&User> for Address`]:go[Add a `MailAddress` method to your user] to choose where the code goes. The mail is queued, so make sure a [queue worker](../production/queues-and-files.md) is running.

A user may ask for another code. Halogen sends at most two per minute, and the first one counts. In each browser, only the last code that it asked for works. A code from one browser doesn't work in another.

## Offering passkeys

A passkey lets the user confirm with their fingerprint, their face or a security key. You may offer it using the :rust[`passkeys`]:go[`Passkeys`] method:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/passkeys]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/codes/passkeys.go#users-and-access/mfa/passkeys]{meta='title="admin/panel.go"'}

Users may add several, such as one for their laptop and one for their phone, and give each a name. When the panel asks for a passkey, the user has five minutes and one try. After that, the page asks again.

Browsers only allow passkeys over HTTPS or on `localhost`. Set `APP_URL` to the address where your team opens the panel. :rust[Passkeys also need Halogen's `passkeys` feature, which is on by default.]

:::warning
A passkey belongs to the host in `APP_URL`. If you move your panel to another host, the old passkeys stop working. The same happens if you rename the table of your users. Give your users another factor before you do either.
:::

### Signing in without a password [#sign-in-with-a-passkey]

You may also let users sign in with a passkey alone, using the panel's :rust[`passkey_login`]:go[`PasskeyLogin`] method:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/passkey-login]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/passkeylogin/panel.go#users-and-access/mfa/passkey-login]{meta='title="admin/panel.go"'}

The login page then has a **Sign in with a passkey** button. The device already checks who the user is, so the panel asks for no password and no second step. The panel's [login limits](login.md) still apply. An unknown passkey takes as long to refuse as a known one.

This method needs passkeys and the panel's own login page. Password managers may find where users manage their passkeys at `/.well-known/passkey-endpoints`.

## Changing a factor

Turning a factor on or off is sensitive, so the panel first asks the user to [confirm who they are](profile.md). The same is true when they replace their recovery codes. A JSON request without a recent confirmation gets a `423`.

If the panel requires a factor, a user who logged in recently may set up their first one without confirming. Recently means within the panel's [confirmation time](profile.md). The panel's own login pages record the login for this. If your application has its own login page, call :rust[`halogen::accounts::record_login(&session, &user)`]:go[`accounts.RecordLogin(r, user)`] after you log the user in.

## Writing your own factor

If your team uses another device or service, you may write a provider for it. In this example, some of the team carry a key fob that shows a code, and a service checks it. The shop saves the fob's number on the user, in a `key_fob_serial` column:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/custom-provider]{meta='title="src/admin/key_fobs.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/provider/key_fobs.go#users-and-access/mfa/custom-provider]{meta='title="admin/key_fobs.go"'}

When a user logs in, Halogen asks each provider whether they turned it on. If they turned on several, they only need to pass one. Halogen prepares the one that they choose, and then checks their answer. Every try counts toward the five per minute.

Here is what each method does:

| Rust | Go | Does |
|---|---|---|
| `id` | `ID` | Names the provider in URLs. Use a name in kebab case that no other factor has. |
| `label` | `Label` | Gives the name that the user reads. |
| `is_enabled` | `IsEnabled` | Says whether the user has turned this factor on. |
| `input` | `Input` | Asks for a code of some length, or for a passkey. |
| `find_user` | | Loads the user again while they aren't logged in yet. |
| `prepare` | `Prepare` | Gets ready to ask, for example by sending a code. |
| `verify` | `Verify` | Checks the answer. |
| `disable` | `Disable` | Turns the factor off and removes what it saved. |
| `actions` | `Actions` | Adds buttons to the user's profile. |

If your provider sends a code, return :rust[`Prepared::CodeSent`]:go[`accounts.Prepared{CodeSent: true}`] from :rust[`prepare`]:go[`Prepare`]. The page then offers to send another. To make the user wait, return :rust[`Prepared::Throttled` with the seconds left]:go[a `*rate.TooManyAttemptsError`].

:::warning
Accept each code only once. If you save a code yourself, save it under the user, the panel and the session of the :rust[`Challenge`]:go[`accounts.Challenge`].
:::

### Managing the factor on the profile

Your provider may add buttons to the profile, such as one to set the factor up. :rust[Add them in its `actions` method.]:go[For this, give it an `Actions` method, which is the `accounts.MultiFactorAuthenticationProviderActions` interface.] Each is a [panel action](../actions/index.md), and Halogen asks the user to confirm who they are before it runs:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/provider-action]{meta='title="src/admin/report_lost_fob.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/provider/report_lost_fob.go#users-and-access/mfa/provider-action]{meta='title="admin/report_lost_fob.go"'}

A user only sees the actions that :rust[`authorize`]:go[`Authorize`] allows. This means you may show **Set up** while the factor is off, and **Turn off** while it is on. For the code itself, use a [one-time code input](../forms/text-input.md), and check it before you save.

### Adding the factor to your panel

To offer your factor with the built-in ones, use the :rust[`provider`]:go[`Provider`] method:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/provider]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/provider/factors.go#users-and-access/mfa/provider]{meta='title="admin/panel.go"'}

You may also add it to the panel itself, using :rust[`multi_factor_authentication_provider`]:go[`MultiFactorAuthenticationProvider`]. This is what a [plugin](../plugins/build-a-plugin.md) does, as it doesn't know which factors the panel offers:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/panel-provider]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/provider/panel.go#users-and-access/mfa/panel-provider]{meta='title="admin/panel.go"'}

## Asking for a code in your own pages

For an action of the panel, you don't need to write anything. Call :rust[`requires_password_confirmation`]:go[`RequiresPasswordConfirmation`] on it, as the [profile page](profile.md) shows. Halogen then asks for the user's factor, or for their password if they have none.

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

## Helping a user who lost their device

If a user has no phone and no recovery codes left, an admin has to clear their factors. You may do so with a function like this one:

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/5]{meta='title="src/admin/actions/reset_second_factors.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/reset/reset_second_factors.go#users-and-access/mfa/5]{meta='title="admin/reset_second_factors.go"'}

Call it from a [record action](../actions/index.md) that only admins may run. If you wrote a provider, call its :rust[`disable`]:go[`Disable`] method too. The user then logs in with their password alone. If the panel requires a factor, they have to set one up again before they see anything else.

## Testing the login

In a test, you may go through the whole login by reading the code from the mail. If the login isn't what you test, you may say that the user already passed it:

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/mfa.rs#users-and-access/mfa/6]{meta='title="tests/multi_factor_authentication.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/tests/multi_factor_authentication_test.go#users-and-access/mfa/6]{meta='title="tests/multi_factor_authentication_test.go"'}

## Available methods

These belong to the panel:

| Option | Rust | Go | Does |
|---|---|---|---|
| Factors | `multi_factor_authentication` | `MultiFactorAuthentication` | Choose the factors to offer. |
| Passkey login | `passkey_login` | `PasskeyLogin` | Let users sign in without a password. |
| One factor | `multi_factor_authentication_provider` | `MultiFactorAuthenticationProvider` | Add a factor beside the others. |

These belong to the factors that you pass:

| Option | Rust | Go | Does |
|---|---|---|---|
| Authenticator app | `app` | `App` | Offer codes from an app. |
| Email | `email` | `Email` | Offer codes by email. |
| Passkeys | `passkeys` | `Passkeys` | Offer passkeys. |
| Your own | `provider` | `Provider` | Offer a factor that you wrote. |
| Required | `required`, `required_for` | `Required`, `RequiredFor` | Ask everyone, or some users, to have one. |
| App's name | `brand_name` | `BrandName` | Name your panel in the app. |
| Recovery codes | `recoverable`, `recovery_code_count` | `Recoverable`, `RecoveryCodeCount` | Give codes for a lost phone. |
| Fresh codes | `without_recovery_code_regeneration` | `WithoutRecoveryCodeRegeneration` | Remove the button that replaces them. |
| Code's life | `code_expiry` | `CodeExpiry` | Choose how long an emailed code lasts. |
