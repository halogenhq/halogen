---
title: "Configure multi-factor authentication"
description: Offer authenticator codes, emailed codes, passkeys or a factor of your own, with optional enrollment requirements for selected users.
type: how-to
related:
  - users-and-access/profile
  - users-and-access/password-confirmation
  - forms/one-time-code-input
  - testing/accounts
  - reference/optional-features
prerequisites:
  - users-and-access/login
filament: multiFactorAuthentication
---

Challenge users after their password and require selected roles to enroll a second factor. Register a [profile](profile.md) where users can set up and remove their factors.

## Configure providers and required enrollment

Shop's team can choose an authenticator app with recovery codes, emailed codes or passkeys. To make enrollment mandatory for admins, define `SecurityPolicy::requires_multi_factor_authentication` and pass it to `required_for`. Keep the renderer when applying these registrations to your panel.

::include[../../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/1]{meta='title="src/admin/mod.rs"'}

Use `required()` to cover everyone. Omit both requirements to make enrollment optional. A missing profile or duplicate provider ID fails boot.

## Add storage to the user model

Derive the storage traits for the providers you offer. This `User` model imports `Encrypted` for secrets and `Json` for passkeys. Keep your mail address conversion for email delivery and your `is_admin` method for the enrollment rule.

::include[../../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/2]{meta='title="src/models/user.rs"'}

| Provider | Derive | Fields |
|---|---|---|
| Authenticator app | `HasAppAuthentication` | Encrypted secret and last accepted step |
| Recovery codes | `HasAppAuthenticationRecovery` | Encrypted list of codes |
| Email | `HasEmailAuthentication` | Boolean enabled flag |
| Passkeys | `HasPasskeys` | JSON list of `Passkey` values |

Keep the secret, last step, recovery codes and passkeys out of serialized user data with `#[serde(skip)]`. Rust checks the derives and field types.

The migration's `migrate` function alters `users` through the supplied transaction. The email flag defaults to false. The other four columns allow nulls.

::include[../../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/3]{meta='title="database/migrations/2026_12_10_015000_add_second_factors_to_users_table.rs"'}

## Complete challenges and enrollment

After credentials pass, a user with an active factor goes to `{panel}/multi-factor-authentication/challenge`. The pending login lasts ten minutes. All providers share five attempts per minute per user. Each attempt counts before verification.

A valid answer completes login. An expired challenge, a password change or removal of all factors sends the user back to login. Users signed in elsewhere still face the panel challenge. JSON requests that require a challenge get `403`.

A user required to enroll who has no active provider goes to `{panel}/multi-factor-authentication/set-up`. The challenge, setup and logout routes stay available.

## Confirm before a factor changes

Every change of a second factor needs a [recent confirmation](password-confirmation.md#what-counts-as-a-confirmation): turning one on or off, replacing the recovery codes, adding or removing a passkey, and the actions of your own provider. Someone who finds an unlocked session can neither turn yours off nor add one of theirs.

Users with a factor confirm with it or with a recovery code, and the others with their password. A change without a confirmation leads to the confirm page and back to the profile, and answers a script with `423`.

The set-up that the panel requires asks for nothing more. The login that led there stands for the confirmation, until the confirmation's timeout passes or the user has a factor. A user who returned with a remember cookie confirms first.

## Configure authenticator codes

Pass `app_codes()` to `MultiFactorAuthentication::app` to show **Shop admin** as the issuer and issue ten recovery codes.

::include[../../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/4]{meta='title="src/admin/mod.rs"'}

The app uses six-digit SHA-1 TOTP codes with 30-second periods. Halogen accepts one period on either side and conditionally stores the accepted step. Concurrent submissions can't spend the same step twice. A first code proves that the app holds the secret before the panel turns it on.

`recoverable()` issues eight single-use codes by default. Change the count with `recovery_code_count`. Users see the codes once and should store them safely. Call `without_recovery_code_regeneration()` to remove the replacement control.

## Configure emailed codes

Email codes contain six digits and expire after four minutes. `EmailAuthentication::code_expiry` takes another length of time, such as `code_expiry(10.minutes())` with `laravel::time::ToSpan` imported. The cached hash belongs to the user, panel and browser session. A successful check spends the code.

Requesting another code replaces the earlier one, at most twice per minute per user. Run a queue worker to deliver `EmailAuthenticationCode` to the model's mail address. The message tells the user how many minutes the code lasts.

Turning email codes on takes a mailed code, which proves that the address works.

## Offer passkeys

The default-enabled `passkeys` feature lets users register, name and remove WebAuthn credentials on their profile. Use the same HTTPS origin or localhost for enrollment and login. `APP_URL` supplies the relying party: its origin, with the host as the relying party's ID.

Each ceremony belongs to the browser that started it, lasts five minutes and works once. The assertion must match a credential registered to the user.

## Add a provider of your own

Implement [`MultiFactorAuthenticationProvider`](https://docs.rs/halogen/latest/halogen/auth/trait.MultiFactorAuthenticationProvider.html) and pass it to `MultiFactorAuthentication::provider`. For example, an application or plugin can send codes by text message.

| Method | Responsibility |
|---|---|
| `id` | Supply the unique provider name used in requests and URLs |
| `label` | Name the method on the profile and challenge |
| `is_enabled` | Read the user's enrollment state |
| `input` | Specify a code length or passkey assertion |
| `find_user` | Reload the account before login completes |
| `prepare` | Start a challenge or send a replacement code |
| `verify` | Check and spend the answer |
| `disable` | Clear stored credentials and disable the factor |
| `actions` | Supply enrollment and removal controls |

Scope state saved by `prepare` to the user, panel and session in `Challenge`. A code sent to one browser must fail in another.

### Setting it up from the profile

The profile and setup page show the provider's label and enrollment state. Add [user menu actions](../panels/user-menu.md#add-links-and-actions) to `ProviderActions` in display order. Each runs for the signed-in user without a record, and requires a recent confirmation without a setter of yours.

Use `authorize` to show setup while the factor is off and removal while it's on. A setup modal can collect the code with [`OneTimeCodeInput`](../forms/one-time-code-input.md). In `handle`, verify it before saving enrollment or return a field error.

Buttons post to `{panel}/multi-factor-authentication/{provider}/actions/{action}`. Unknown providers or actions return `404`, denials return `403`, a missing confirmation `423` and invalid input `422`. After success the page shows the toast and refreshes enrollment. A built-in action name or a modal that can't submit fails boot.

## Reset a user's factors

Authorize the recovery action before calling `reset_second_factors(&mut User)`. This async helper clears the app secret and recovery codes, disables email authentication and empties the passkey list.

::include[../../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/5]{meta='title="src/admin/actions/reset_second_factors.rs"'}

For a custom provider, call its `disable` method. During impersonation the actor's challenge covers the target. Recent password confirmation stays tied to each user.

## Test a challenge

Fake mail and enable email authentication for Olivia. The test submits her password, opens the challenge to trigger delivery and submits the mailed code. Both challenge requests carry the login cookies.

::include[../../../rust/examples/shop/docs/users-and-access/tests/samples/mfa.rs#users-and-access/mfa/6]{meta='title="tests/multi_factor_authentication.rs"'}

The final request opens Orders with `acting_as_past_challenge(&olivia)`. It skips the login and carries the session that a passed challenge leaves, as the tests of the rest of your panel do.

Test required enrollment, invalid and replayed answers, expiry and removal too. A request that changes a factor adds [`with_password_confirmed`](../testing/accounts.md#confirm-the-password). `FakeAuthenticator` registers and answers [a passkey](../testing/accounts.md#answer-the-challenge) for the panel's origin. For a provider of your own, `FakeMultiFactorAuthenticationProvider` accepts a fixed code for enabled users and records prepared challenges and accepted answers.

## See also

- **Explanation** [Users and access](index.md)
- **How-to** [Ask for the password again](password-confirmation.md)
- **Reference** [Optional features](../reference/optional-features.md)
- **Testing** [Test account flows](../testing/accounts.md)
