---
title: "Configure multi-factor authentication"
description: Ask for an authenticator code, an emailed code, a passkey or your own factor after the password, require one, or sign in with a passkey.
type: how-to
related:
  - users-and-access/profile
  - users-and-access/password-confirmation
  - forms/text-input
  - testing/accounts
  - reference/optional-features
prerequisites:
  - users-and-access/login
filament: multiFactorAuthentication
---

A second factor keeps a leaked password from opening the panel. Users set theirs up on their [profile](profile.md), and the panel asks for it after the password.

## Configure providers and required enrollment

Shop's team chooses between an authenticator app with recovery codes, emailed codes and passkeys, and admins must set one up. `RequiredFor` takes a policy's function without a record, whose ability allows the users who must:

::include[../../../go/examples/shop/docs/users-and-access/mfa/admin/panel.go#users-and-access/mfa/1]{meta='title="admin/panel.go"'}

`Required()` asks a factor of everyone, and without either setter a second factor is optional. The function alone decides who must. The requirement restricts a user, so the panel's [abilities](../resources/authorization.md#answer-before-the-policies) leave it out and no hook or role lifts it, even when `ability.New` declares the function. The challenge offers a user's active providers in the order that you add them, and opens on the first.

A panel without a profile fails the boot, and so does one with a provider twice:

```text
halogen: the admin panel needs a Profile where users manage multi-factor authentication
```

## Add storage to the user model

Each provider keeps its state in columns of the user's row. The fields' types come from Laravel Go's `crypt` and `db` packages and from `halogenhq.dev/halogen/accounts`:

::include[../../../go/examples/shop/models/user.go#users-and-access/mfa/2]{meta='title="models/user.go"'}

| Provider | Columns | Types |
|---|---|---|
| Authenticator app | `app_authentication_secret`, `app_authentication_last_step` | `*crypt.Encrypted[string]`, `*int64` |
| Recovery codes | `app_authentication_recovery_codes` | `*crypt.Encrypted[[]string]` |
| Email | `has_email_authentication` | `bool` |
| Passkeys | `passkeys` | `*db.JSON[[]accounts.Passkey]` |

The boot checks the columns of the providers that you offer. It names each one that is missing, has another type or lacks the `json:"-"` tag, which keeps secrets and passkeys out of the user's JSON. The email flag may be public. Emailed codes also need the user's address, from a `MailAddress() mail.Address` method.

The migration adds the five columns. The email flag starts false, and the others start null:

::include[../../../go/examples/shop/database/migrations/second_factors.go#users-and-access/mfa/3]{meta='title="database/migrations/second_factors.go"'}

## Complete challenges and enrollment

A user with an active factor goes from the password to `{panel}/multi-factor-authentication/challenge`. They aren't logged in until they pass it, and the password that they gave counts for ten minutes. All providers share five answers a minute per user, and an answer counts before the panel checks it.

After ten minutes, or once the password changes or every factor is off, the challenge sends the user back to the login page. A user who logged in elsewhere in the application meets the challenge too. A JSON request that needs it gets a `403`.

A user who must have a factor and has none goes to `{panel}/multi-factor-authentication/set-up`, and reaches the page that they wanted from there. They can always log out instead.

## Confirm before a factor changes

Every change of a second factor needs a [recent confirmation](password-confirmation.md#what-counts-as-a-confirmation): turning one on or off, replacing the recovery codes, adding or removing a passkey, and the actions of a provider of your own. Someone who finds an unlocked session can neither turn off the user's factor nor add one of their own.

A user with a factor confirms with it or with a recovery code, and any other user with their password. A change without a confirmation leads to the confirm page and back to the profile, and answers a script with a `423`.

The set-up that the panel requires asks for nothing more. The login that led there stands for the confirmation, until the confirmation's timeout passes or the user has a factor. A user who returned with a remember cookie confirms first.

## Configure authenticator codes

`App` takes the app's settings. These show **Shop admin** as the account's issuer and give ten recovery codes:

::include[../../../go/examples/shop/docs/users-and-access/mfa/codes/codes.go#users-and-access/mfa/4]{meta='title="admin/codes.go"'}

The codes are SHA-1 TOTP codes of six digits, one every 30 seconds. The panel also accepts the code before the current one and the code after it. It stores the period of each code that passes, so of two requests with one code, only one passes. A first code turns the app on, which shows that the app holds its key.

`Recoverable` gives the user eight single-use codes, unless `RecoveryCodeCount` sets another number. They show once, as the user turns the app on or replaces them. `WithoutRecoveryCodeRegeneration` takes away the button that replaces them.

## Configure emailed codes

An emailed code has six digits and lasts four minutes, or the time that `CodeExpiry` gives it, such as `CodeExpiry(10 * time.Minute)`. The cache keeps its hash for this user, panel and browser, and a correct answer spends it.

Turning emailed codes on takes one code, which shows that the address works. At a login, the code goes out as the challenge opens on the email provider, and reloading the page sends no other. **Send a new code** replaces it, twice a minute per user at most. `accounts.EmailAuthenticationCode` is a queued mail, so production needs a [queue worker](../deployment/workers.md).

## Offer passkeys

`Passkeys` lets a user add passkeys on their profile, name each one and remove it. A passkey is a key on the user's device, which they unlock with their fingerprint, their face or the device's PIN. Halogen checks it with [go-webauthn](https://github.com/go-webauthn/webauthn).

A passkey belongs to the domain of `APP_URL` and works at that address alone, over HTTPS or on `localhost`. A change of domain leaves every passkey behind. The profile asks the device to keep the passkey with its account, so that the login page can offer it, and a security key without room for one refuses to add it. WebAuthn has no passkeys for an IP address, so an `APP_URL` that holds one fails the boot:

```text
halogen: the admin panel's passkeys need an application URL whose host is a domain, such as https://example.com or http://localhost, but APP_URL is "http://127.0.0.1:8000": the value must be a domain and not an IP address
```

Each visit of the challenge starts a ceremony, which replaces the one before it. It belongs to the browser that opened the page, lasts five minutes and takes one answer. The panel refuses an answer for another origin or domain, one whose device didn't verify the user, and one from a passkey that the user doesn't have.

Some devices count each use of a passkey. Where the count doesn't grow, someone copied the key, and the panel refuses the answer.

### Sign in with a passkey

The panel's `PasskeyLogin` lets a passkey sign its user in from the login page, with no password and no second step. The passkey proves both the device and the fingerprint, face or PIN that unlocked it, which is what the second factor asks for:

::include[../../../go/examples/shop/docs/users-and-access/mfa/passkeylogin/panel.go#users-and-access/mfa/passkey-login]{meta='title="admin/panel.go"'}

The login page shows **Sign in with a passkey**, and the browser offers the device's passkeys for the panel in the login field's autofill. Both ask the device to verify the user. The login's [timebox](login.md#make-every-attempt-take-as-long) and the network's [limit of failed logins](login.md#limit-failed-logins) apply, and a refusal reads **This passkey couldn't sign you in. Try again.** A success dispatches `halogen.LoggedIn` and returns the user to the page they asked for.

The panel finds the user by the passkey's credential ID, through a JSON query over the `passkeys` column of the users' table, and checks the handle that the device keeps for them. The panel's access ability decides whether the user may enter, as it does after a password.

`/.well-known/passkey-endpoints` sends a password manager's user to the profile to add and manage passkeys. In a panel with tenants it names the panel's home, which leads the user to their tenant. A host has one such address, which the first of its panels with a passkey login answers.

A panel without passkeys, or with `WithoutLogin`, fails the boot:

```text
halogen: the admin panel has a passkey login but no passkeys, which users add on their profile: add accounts.NewMultiFactorAuthentication().Passkeys(accounts.NewPasskeyAuthentication())
halogen: the admin panel has a passkey login and no login page, where its button shows: drop WithoutLogin
```

## Add a provider of your own

A type of yours that implements [`accounts.MultiFactorAuthenticationProvider`](https://pkg.go.dev/halogenhq.dev/halogen/accounts#MultiFactorAuthenticationProvider) is a factor too, such as codes by text message. Add it with `Provider`. A plugin adds its own with the panel's `MultiFactorAuthenticationProvider`.

| Method | Responsibility |
|---|---|
| `ID` | The provider's name in requests and URLs, in kebab case, other than `app`, `email` and `passkey` |
| `Label` | Its name on the profile and the challenge, in the request's locale |
| `IsEnabled` | Whether the user turned it on |
| `Input` | What the challenge asks for: a code of a number of digits, or a passkey |
| `Prepare` | Get the challenge ready, such as sending a code, and report what it did |
| `Verify` | Check the answer and spend it |
| `Disable` | Turn the factor off and clear what it stored |

`Prepare` runs as the challenge first opens on the provider, and returns an `accounts.Prepared`. With `CodeSent`, the challenge offers to send another code, which runs `Prepare` again. A `*rate.TooManyAttemptsError` leaves the last code standing.

Keep what `Prepare` saves under the `User`, `Panel` and `Session` of its `accounts.Challenge`, so that a code sent to one browser fails in another.

### Setting it up from the profile

The profile and the set-up page show the provider's label and whether it's on. To let users change that, implement `accounts.MultiFactorAuthenticationProviderActions`. Its `Actions` returns [actions of the user menu's kind](../panels/user-menu.md#add-links-and-actions), in the order that they show. Each requires a recent confirmation, with no setter of yours.

Let `Authorize` allow the set-up while the factor is off, and its removal while it's on. A set-up modal can take the code with a [`OneTimeCodeInput`](../../forms/text-input.md#one-time-code-input), and its `Handle` verifies the code before it saves the factor.

Each action posts to `{panel}/multi-factor-authentication/{provider}/actions/{action}`. An unknown provider or action answers `404`, a refusal `403`, a missing confirmation `423` and invalid input `422`. Two actions of one name fail the boot.

## Reset a user's factors

A colleague who loses their device needs someone else to clear their factors. This function clears all of them in one query:

::include[../../../go/examples/shop/docs/users-and-access/mfa/reset/reset_second_factors.go#users-and-access/mfa/5]{meta='title="admin/reset_second_factors.go"'}

Call it from a [record action](../actions/write-an-action.md) whose `Authorize` says who may. For a provider of your own, call its `Disable` as well.

## Test a challenge

The test turns on emailed codes for an admin, logs in with the password, opens the challenge, which mails the code, and answers with it, all from one browser:

::include[../../../go/examples/shop/docs/users-and-access/mfa/tests/multi_factor_authentication_test.go#users-and-access/mfa/6]{meta='title="tests/multi_factor_authentication_test.go"'}

The last request acts as the admin with the challenge passed, through `halogentest.WithMultiFactorChallengePassed`. The tests of the rest of your panel start the same way.

Test the required set-up, a wrong answer and a code used twice as well. A request that changes a factor starts from [`halogentest.WithPasswordConfirmed`](../testing/accounts.md#confirm-the-password). `halogentest.NewFakeAuthenticator` adds a passkey and [answers with it](../testing/accounts.md#answer-the-challenge). `halogentest.NewFakeMultiFactorAuthenticationProvider` stands in for a provider of your own: it takes one fixed code, and records the challenges that it prepared and passed.

## See also

- Explanation: [Users and access](index.md)
- How-to: [Ask for the password again](password-confirmation.md)
- Reference: [Optional features](../reference/optional-features.md)
- Testing: [Test account flows](../testing/accounts.md)
