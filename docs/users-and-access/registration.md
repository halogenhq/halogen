---
title: Registration and password reset
description: Let colleagues create accounts, verify their addresses and request password reset links through the panel.
type: how-to
related:
  - users-and-access/login
  - users-and-access/profile
  - users-and-access/mfa
  - test-and-deploy/test-actions
---

Offer sign-up to colleagues with a work address and require verification before they can open the panel.

::include[../../rust/examples/shop/docs/users-and-access/src/registration.rs#users-and-access/registration/2]{meta='title="src/admin/pages/register.rs"'}

::include[../../go/examples/shop/docs/users-and-access/registration/admin/register.go#users-and-access/registration/2]{meta='title="admin/register.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Sign-up | `registration` | `Registration` | Adds **Sign up** to the login page. |
| Sign-up path | `registration_route_slug` | `RegistrationRouteSlug` | Replaces the `register` segment. |
| Verification | `email_verification` | `EmailVerification` | Sends unverified users to a prompt. |
| Recovery | `password_reset` | `PasswordReset` | Adds **Forgot password?** and the reset forms. |
| Link request | `request_password_reset_route_slug` | `RequestPasswordResetRouteSlug` | Replaces `forgot-password`. |
| Password entry | `reset_password_route_slug` | `ResetPasswordRouteSlug` | Replaces `reset-password`. |

## Register a colleague

Generate the starting page with :rust[`cargo run -- make:halogen-page Register --registration`]:go[`laravel make:halogen-page Register --registration`].

:::rust
Implement `halogen::auth::Registration`. Place the supplied `RegistrationFields` in the form. Normalize the address with `dehydrate_state_with` and check `unique_in(User::email)`. In `register`, reject an outside address with `InvalidInput` and create the user from `NewAccount`.
:::

:::go
Pass the form and creation callback to `accounts.NewRegistration`. Include the panel's login field. The panel adds and checks the password and its confirmation. Normalize the address with `DehydrateStateFunc`, check `UniqueIn` and hash the password with `hash.Make`. Return a `*web.InputError` for an outside address.
:::

The registration form has no backing model. Use the explicit uniqueness check above and keep a unique database index on the login. Set the role in the creation code. Allow unverified team members through [panel admission](index.md#panel-access) so they can reach verification.

::include[../../rust/examples/shop/docs/users-and-access/src/registration.rs#users-and-access/registration/3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/registration/admin/panel.go#users-and-access/registration/3]{meta='title="admin/panel.go"'}

If you use the application's login page, add its sign-up link yourself. Sign-up allows two attempts per minute per network and two per login. Successful registration dispatches Laravel's and Halogen's `Registered` events and signs the user in.

### Collect additional requirements

Use :rust[`ends_with`]:go[`EndsWith`] for the work domain and :rust[`accepted`]:go[`Accepted`] for the team's rules.

::include[../../rust/examples/shop/docs/users-and-access/src/registration.rs#users-and-access/registration/4]{meta='title="src/admin/pages/register.rs"'}

::include[../../go/examples/shop/docs/users-and-access/registration/rules/register.go#users-and-access/registration/4]{meta='title="admin/register.go"'}

:rust[Read additional values from `account.data`.]:go[Read additional values from the submitted `SignUp`.] Check that registration leaves the user at the verification prompt.

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/registration.rs#users-and-access/registration/5]{meta='title="tests/registration.rs"'}

::include[../../go/examples/shop/docs/users-and-access/registration/tests/registration_test.go#users-and-access/registration/5]{meta='title="tests/registration_test.go"'}

## Email verification

Configure mail delivery and a [queue worker](../test-and-deploy/workers.md). Enable verification even if accounts come from another application page.

::include[../../rust/examples/shop/docs/users-and-access/src/registration.rs#users-and-access/registration/email-verification-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/registration/email-verification/admin/panel.go#users-and-access/registration/email-verification-1]{meta='title="admin/panel.go"'}

The user must provide a verification timestamp and a mail address. :rust[Derive `MustVerifyEmail` and implement `From<&User> for Address`.]:go[Implement `auth.MustVerifyEmail` and `mail.Recipient` with `MailAddress`.]

::include[../../rust/examples/shop/docs/users-and-access/src/registration.rs#users-and-access/registration/email-verification-2]{meta='title="src/models/user.rs"'}

::include[../../go/examples/shop/models/user.go#users-and-access/registration/email-verification-2]{meta='title="models/user.go"'}

Register the signed link's destination in the application.

:::rust
Mark the verification handler with `#[laravel::auth::page(verify_email)]`. Call `verify()` on `EmailVerification<User>` and return to the intended page.
:::

:::go
Name the route `verification.verify`, include `{id}` and `{hash}`, and call `auth.VerifyEmail`. Add `auth.Session` to the application's web stack so the handler sees the signed-in user.
:::

::include[../../rust/examples/shop/docs/users-and-access/tests/samples/registration.rs#users-and-access/registration/email-verification-3]{meta='title="src/http.rs"'}

::include[../../go/examples/shop/docs/users-and-access/registration/email-verification/verification/verification.go#users-and-access/registration/email-verification-3]{meta='title="verification/verification.go"'}

::include[../../go/examples/shop/docs/users-and-access/registration/email-verification/routes/web.go#users-and-access/registration/email-verification-3]{meta='title="routes/web.go"'}

::include[../../go/examples/shop/docs/users-and-access/registration/email-verification/bootstrap/app.go#users-and-access/registration/email-verification-3]{meta='title="bootstrap/app.go"'}

An unverified visit goes to `{panel}/verify-email`. JSON requests receive `403`. The prompt allows two resends per minute per user. After verification, the user can return to the requested page. To keep an existing address until its replacement is verified, use [email change](profile.md#email-change).

## Password reset

Enable recovery and supply the user's mail address.

::include[../../rust/examples/shop/docs/users-and-access/src/registration.rs#users-and-access/registration/password-reset-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/users-and-access/registration/password-reset/admin/panel.go#users-and-access/registration/password-reset-1]{meta='title="admin/panel.go"'}

::include[../../rust/examples/shop/docs/users-and-access/src/registration.rs#users-and-access/registration/password-reset-2]{meta='title="src/models/user.rs"'}

::include[../../go/examples/shop/models/user.go#users-and-access/registration/password-reset-2]{meta='title="models/user.go"'}

:::rust
A custom user provider that logs users in by another column needs `UserProvider::find_by_email` for recovery.
:::

:::go
The user provider's `FindByEmail` looks up the address. Give only one panel the application's `password.reset` route. When a tenant segment directly follows the panel path, the link uses `{panel}/{token}/reset-password`.
:::

By default `{panel}/forgot-password` queues a link to `{panel}/reset-password/{token}` for an admitted account. The form gives the same response for an unknown address or a refused account. The [login timebox](login.md#make-every-attempt-take-as-long) applies.

Each form allows two submissions per minute per network. Setting the password also allows two per minute per address. A link expires after 60 minutes or its first successful use. An expired link offers another request. A successful reset ends other sessions and returns the user to login. Listen for `PasswordResetRequested` and `PasswordReset` in :rust[`halogen::events`]:go[`halogen`]. [Custom recovery forms](login.md#replace-the-password-reset-pages) keep these checks.
