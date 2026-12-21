---
title: Multi-factor authentication
description: Offer authenticator codes, email codes and passkeys, require enrollment by role and let users sign in with a passkey.
type: how-to
related:
  - users-and-access/profile
  - users-and-access/login
  - users-and-access/social-login
  - testing/accounts
---

Give Shop's team a choice of second factors and require admins to enroll.

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/admin/panel.go#users-and-access/mfa/1]{meta='title="admin/panel.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Configuration | `multi_factor_authentication` | `MultiFactorAuthentication` | Sets the providers offered on the profile. |
| Enrollment | `required`, `required_for` | `Required`, `RequiredFor` | Requires everyone or selected users to enroll. Optional by default. |
| Authenticator | `app`, `brand_name` | `App`, `BrandName` | Offers authenticator codes and names their issuer. |
| Recovery | `recoverable`, `recovery_code_count` | `Recoverable`, `RecoveryCodeCount` | Issues single-use recovery codes, eight by default when enabled. |
| Replacement | `without_recovery_code_regeneration` | `WithoutRecoveryCodeRegeneration` | Removes the button to replace recovery codes. |
| Email | `email`, `code_expiry` | `Email`, `CodeExpiry` | Offers emailed codes valid for four minutes by default. |
| Passkeys | `passkeys` | `Passkeys` | Lets users enroll devices on their profile. |
| Passwordless login | `passkey_login` | `PasskeyLogin` | Offers passkeys on the login page. |
| Custom factor | `provider` | `Provider` | Adds a provider to the configuration. |
| Panel extension | `multi_factor_authentication_provider` | `MultiFactorAuthenticationProvider` | Adds a provider directly to the panel. |

## Add storage to the user model

Register a [profile](profile.md). Boot fails without one or with duplicate provider IDs.

:::rust
Derive `HasAppAuthentication`, `HasAppAuthenticationRecovery`, `HasEmailAuthentication` and `HasPasskeys` for the factors you offer. Use `Encrypted` for secrets and recovery codes and `Json` for passkeys. Exclude private fields from serialization with `#[serde(skip)]`.
:::

:::go
Use `crypt.Encrypted` for the app secret and recovery codes and `db.JSON` for passkeys. Keep private fields out of responses with `json:"-"`. Supply `MailAddress` for email codes.
:::

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/2]{meta='title="src/models/user.rs"'}

::include[../../go/examples/shop/models/user.go#users-and-access/mfa/2]{meta='title="models/user.go"'}

Migrate the corresponding columns before enabling the providers.

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/3]{meta='title="database/migrations/2026_12_10_015000_add_second_factors_to_users_table.rs"'}

::include[../../go/examples/shop/database/migrations/second_factors.go#users-and-access/mfa/3]{meta='title="database/migrations/second_factors.go"'}

## Complete a challenge

After a correct password, an enrolled user has ten minutes to complete `{panel}/multi-factor-authentication/challenge`. The providers share five answers per minute per user. A session started elsewhere in the application also needs the challenge. A JSON request that needs it gets `403`.

A user required to enroll goes to `{panel}/multi-factor-authentication/set-up` until they enable a factor.

### Confirm before a factor changes

Adding or removing a factor, replacing recovery codes and running provider actions require [recent confirmation](profile.md#what-counts-as-a-confirmation). A JSON request without it gets `423`. Required first enrollment can use a recent login.

## Configure codes

Set the issuer shown in the authenticator and the number of recovery codes.

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/codes/codes.go#users-and-access/mfa/4]{meta='title="admin/codes.go"'}

The authenticator generates six digits every 30 seconds. The panel accepts the adjacent periods too and records the accepted step. Save recovery codes when they appear. Replacing them invalidates the earlier set.

Email codes have six digits. Run a [queue worker](../rust/deployment/workers.md) to deliver `EmailAuthenticationCode`. A resend replaces the last code. A user can request two sends per minute.

## Offer passkeys

:rust[Keep the default `passkeys` feature enabled.] Set `APP_URL` to the origin where users enroll, over HTTPS or on localhost. The browser has five minutes to finish registration or sign-in. Each challenge accepts one answer.

:::warning
Moving the panel to another host can leave users unable to use enrolled passkeys. Arrange another sign-in method before the move.
:::

### Sign in with a passkey [#sign-in-with-a-passkey]

Enable both passkeys and the panel's own login page before offering **Sign in with a passkey**.

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/passkey-login]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/passkeylogin/panel.go#users-and-access/mfa/passkey-login]{meta='title="admin/panel.go"'}

The device verifies the user. A successful sign-in skips the password and second challenge. [Login limits](login.md#limit-failed-logins) and the timebox still apply. Password managers discover the management page through `/.well-known/passkey-endpoints`.

## Add a provider of your own

:::rust
Implement `MultiFactorAuthenticationProvider`. Supply `id`, `label`, `is_enabled`, `input` and `find_user`. Return `Prepared` from `prepare`, check the answer in `verify` and clear enrollment in `disable`. Use `actions` with `ProviderActions` to add profile actions.
:::

:::go
Implement `accounts.MultiFactorAuthenticationProvider`. Supply `ID`, `Label`, `IsEnabled` and `Input`. Return `accounts.Prepared` from `Prepare`, check the answer in `Verify` and clear enrollment in `Disable`. Implement `accounts.MultiFactorAuthenticationProviderActions` to add profile actions through `Actions`.
:::

Scope challenge state to the user, panel and session. Report a sent code with :rust[`Prepared::CodeSent`]:go[`CodeSent`] so the user can request another.

Use a [one-time code input](../rust/forms/one-time-code-input.md) for enrollment. In :rust[`authorize`]:go[`Authorize`], allow setup only while the factor is off. Verify the code in :rust[`handle`]:go[`Handle`] before saving it.

## Restore access after device loss

Call this reset from an authorized [record action](../rust/actions/write-an-action.md). Disable any custom providers too.

::include[../../rust/examples/shop/docs/users-and-access/src/mfa.rs#users-and-access/mfa/5]{meta='title="src/admin/actions/reset_second_factors.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/reset/reset_second_factors.go#users-and-access/mfa/5]{meta='title="admin/reset_second_factors.go"'}

Exercise the email challenge in the same browser that submitted the password.

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/mfa.rs#users-and-access/mfa/6]{meta='title="tests/multi_factor_authentication.rs"'}

::include[../../go/examples/shop/docs/users-and-access/mfa/tests/multi_factor_authentication_test.go#users-and-access/mfa/6]{meta='title="tests/multi_factor_authentication_test.go"'}
