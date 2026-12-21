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

Shop's team chooses between an authenticator app with recovery codes, emailed codes and passkeys. Admins must set one up. `required_for` takes a policy method over the user that says who must:

::include[../../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/1]{meta='title="src/admin/mod.rs"'}

`required()` asks it of everyone, and without either setter a second factor is optional. The challenge offers a user's active providers in the order that you add them.

A panel without a profile, or with two providers of one ID, fails the boot:

```text
it has multi-factor authentication but no profile, where users turn it on and off: add one with `.profile::<EditProfile>()`
its multi-factor authentication has two providers with the ID `sms`, which the challenge can't tell apart: give each its own
```

## Add storage to the user model

Each provider keeps its state in columns of the user's row, through a derive on the model. Shop's `User` derives the four, with `Encrypted` for the secrets and `Json` for the passkeys:

::include[../../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/2]{meta='title="src/models/user.rs"'}

| Provider | Derive | Fields |
|---|---|---|
| Authenticator app | `HasAppAuthentication` | `app_authentication_secret: Option<Encrypted<String>>`, `app_authentication_last_step: Option<i64>` |
| Recovery codes | `HasAppAuthenticationRecovery` | `app_authentication_recovery_codes: Option<Encrypted<Vec<String>>>` |
| Email | `HasEmailAuthentication` | `has_email_authentication: bool` |
| Passkeys | `HasPasskeys` | `passkeys: Option<Json<Vec<Passkey>>>` |

The compiler checks each derive against its fields. `#[serde(skip)]` keeps the secret, the last step, the recovery codes and the passkeys out of the user's JSON. Emailed codes also need the user's mail address, from the model's conversion to a recipient.

The migration's `migrate` function alters `users` in the transaction that it receives. The email flag starts false, and the other four columns start null:

::include[../../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/3]{meta='title="database/migrations/2026_12_10_015000_add_second_factors_to_users_table.rs"'}

## Complete challenges and enrollment

A user with an active factor goes from the password to `{panel}/multi-factor-authentication/challenge`. They aren't logged in until they pass it, and the password they gave counts for ten minutes. All providers share five answers a minute per user, and an answer counts before the panel checks it.

After ten minutes, or once the password changes or every factor is off, the challenge sends the user back to the login page. A user who logged in elsewhere in the application meets the challenge too. A JSON request that needs it gets a `403`.

A user who must have a factor and has none goes to `{panel}/multi-factor-authentication/set-up`, and reaches the page they wanted from there. The challenge, the set-up and the logout stay open to them.

## Confirm before a factor changes

Every change of a second factor needs a [recent confirmation](password-confirmation.md#what-counts-as-a-confirmation): turning one on or off, replacing the recovery codes, adding or removing a passkey, and the actions of a provider of your own. Someone who finds an unlocked session can neither turn off the user's factor nor add one of theirs.

A user with a factor confirms with it or with a recovery code, and any other user with their password. A change without a confirmation leads to the confirm page and back to the profile, and answers a script with a `423`.

The set-up that the panel requires asks for nothing more. The login that led there stands for the confirmation, until the confirmation's timeout passes or the user has a factor. A user who returned with a remember cookie confirms first.

## Configure authenticator codes

`MultiFactorAuthentication::app` takes the app's settings. These show **Shop admin** as the account's issuer and give ten recovery codes:

::include[../../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/4]{meta='title="src/admin/mod.rs"'}

The codes are SHA-1 TOTP codes of six digits, one every 30 seconds. The panel also accepts the code before the current one and the code after it. It stores the period of each code that passes, so of two requests with one code, one passes. A first code turns the app on, which shows that the app holds its key.

`recoverable()` gives the user eight single-use codes unless `recovery_code_count` sets another number. They show once, as the user turns the app on or replaces them. `without_recovery_code_regeneration()` takes away the button that replaces them.

## Configure emailed codes

An emailed code has six digits and lasts four minutes, or the time that `EmailAuthentication::code_expiry` gives it, such as `code_expiry(10.minutes())` with `laravel::time::ToSpan` in scope. The cache keeps its hash for this user, panel and browser, and a correct answer spends it.

Turning emailed codes on takes one, which shows that the address works. **Send a new code** replaces the last one, twice a minute per user at most. `EmailAuthenticationCode` is a queued mail that says how many minutes the code lasts, so production needs a [queue worker](../deployment/workers.md).

## Offer passkeys

The `passkeys` feature, on by default, lets a user add passkeys on their profile, name each one and remove it. A passkey is a key on the user's device, which they unlock with their fingerprint, their face or the device's PIN.

A passkey belongs to the host of `APP_URL`, which the panel takes as the relying party, and works at that origin alone, over HTTPS or on `localhost`. A change of domain leaves every passkey behind. The profile asks the device to keep the passkey with its account, so that the login page can offer it. A security key without room for one refuses to add it.

Each ceremony belongs to the browser that started it, lasts five minutes and takes one answer. The panel refuses an answer from a passkey that the user doesn't have.

### Sign in with a passkey

`Panel::passkey_login` lets a passkey sign its user in from the login page, with no password and no second step. The passkey proves both the device and the fingerprint, face or PIN that unlocked it, which is what the second factor asks for:

::include[../../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/passkey-login]{meta='title="src/admin/mod.rs"'}

The login page shows **Sign in with a passkey**, and the browser offers the device's passkeys for the panel in the login field's autofill. Both ask the device to verify the user. The login's [timebox](login.md#make-every-attempt-take-as-long) and the network's [limit of failed logins](login.md#limit-failed-logins) apply, and a refusal reads **This passkey couldn't sign you in. Try again.** A success dispatches `LoggedIn` and returns the user to the page they asked for.

The derive of `HasPasskeys` finds the user by the passkey's credential ID, through a JSON query over the `passkeys` column of `users`, and the panel checks the handle that the device keeps for them. The panel's access rule decides whether the user may enter, as it does after a password.

`/.well-known/passkey-endpoints` sends a password manager's user to the profile to add and manage passkeys. In a panel with tenants it names the panel's home, which leads the user to their tenant. A host has one such address, which the first of its panels with a passkey login answers.

A panel without passkeys, or with `without_login()`, fails the boot:

```text
it has a passkey login but no passkeys, which users add on their profile: add `MultiFactorAuthentication::new().passkeys(PasskeyAuthentication::new())`
it has a passkey login and no login page, where its button shows: drop `without_login()`
```

## Add a provider of your own

A type of yours that implements [`MultiFactorAuthenticationProvider`](https://docs.rs/halogen/latest/halogen/auth/trait.MultiFactorAuthenticationProvider.html) is a factor too, such as codes by text message. Add it with `MultiFactorAuthentication::provider`.

| Method | Responsibility |
|---|---|
| `id` | The provider's name in requests and URLs |
| `label` | Its name on the profile and the challenge |
| `is_enabled` | Whether the user turned it on |
| `input` | What the challenge asks for: a code of a number of digits, or a passkey |
| `find_user` | The user read again before the login completes |
| `prepare` | Get the challenge ready, such as sending a code, and report what it did as a `Prepared` |
| `verify` | Check the answer and spend it |
| `disable` | Turn the factor off and clear what it stored |
| `actions` | The actions that set it up and turn it off |

Keep what `prepare` saves under the `user`, `panel` and `session` of its `Challenge`. A code sent to one browser must fail in another.

### Setting it up from the profile

The profile and the set-up page show the provider's label and whether it's on. To let users change that, `actions` adds [actions of the user menu's kind](../panels/user-menu.md#add-links-and-actions) to `ProviderActions`, in the order that they show. Each runs for the signed-in user on no record, and requires a recent confirmation with no setter of yours.

Let `authorize` allow the set-up while the factor is off, and its removal while it's on. A set-up modal can take the code with a [`OneTimeCodeInput`](../../forms/text-input.md#one-time-code-input), and its `handle` verifies the code before it saves the factor, or returns a field error.

Each action posts to `{panel}/multi-factor-authentication/{provider}/actions/{action}`. An unknown provider or action answers `404`, a refusal `403`, a missing confirmation `423` and invalid input `422`. After a success, the page shows the toast and the factor's new state. An action that takes a built-in action's name, or whose modal can't submit, fails the boot.

## Reset a user's factors

A colleague who loses their device needs someone else to clear their factors. This function clears the app's secret and recovery codes, turns emailed codes off and empties the passkeys:

::include[../../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/5]{meta='title="src/admin/actions/reset_second_factors.rs"'}

Call it from a [record action](../actions/write-an-action.md) whose `authorize` says who may. For a provider of your own, call its `disable` as well. During an impersonation, the impersonator's challenge covers the user they act as, and each user's confirmation stays their own.

## Test a challenge

The test fakes mail, turns on emailed codes for Olivia, logs in with her password, opens the challenge, which mails the code, and answers with it. Both challenge requests carry the login's cookies:

::include[../../../rust/examples/shop/docs/users-and-access/tests/samples/mfa.rs#users-and-access/mfa/6]{meta='title="tests/multi_factor_authentication.rs"'}

The last request opens the orders with `acting_as_past_challenge(&olivia)`, which acts as her with the session that a passed challenge leaves. The tests of the rest of your panel start the same way.

Test the required set-up, a wrong answer, a code used twice, an expired one and a removal as well. A request that changes a factor adds [`with_password_confirmed`](../testing/accounts.md#confirm-the-password). `FakeAuthenticator` adds a passkey for the panel's origin and [answers with it](../testing/accounts.md#answer-the-challenge). `FakeMultiFactorAuthenticationProvider` stands in for a provider of your own: it takes one fixed code for the users who turned it on, and records the challenges that it prepared and passed.

## See also

- **Explanation** [Users and access](index.md)
- **How-to** [Ask for the password again](password-confirmation.md)
- **Reference** [Optional features](../reference/optional-features.md)
- **Testing** [Test account flows](../testing/accounts.md)
