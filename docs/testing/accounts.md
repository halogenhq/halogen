---
title: Test account flows
description: Test multi-factor challenges, password confirmation, impersonation, email changes, registration and guest access.
type: how-to
related:
  - users-and-access/mfa
  - users-and-access/password-confirmation
  - users-and-access/impersonation
  - users-and-access/email-change
prerequisites:
  - testing
---

Exercise account flows through their routes, using session helpers when a test needs to start after a completed authentication step.

Before you start: [Set up tests](set-up.md). Use the [security-event assertions](events-and-notifications.md#assert-a-security-event) to check each flow's audit events.

## Pass the multi-factor challenge

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::User;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn staff_with_a_second_factor_reach_the_orders(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;

    app.halogen()
        .index::<OrderResource>()
        .acting_as(&staff)
        .with_multi_factor_challenge_passed(&staff)
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index");
    Ok(())
}
```

`acting_as` authenticates without passing the panel's [multi-factor challenge](../users-and-access/mfa.md). Add `with_multi_factor_challenge_passed(&user)` from `PassesMultiFactorChallenges` to seed the completed challenge in the session. For repeated use, wrap authentication and challenge setup in a test support helper. `assert_resource_smoke` performs both steps for its users.

## Answer the challenge

To test the challenge itself, log in with the password and post to `/admin/multi-factor-authentication/challenge` with the login response's cookies:

| Factor | Test input |
|---|---|
| Authenticator app | `{ "provider": "app", "code": .. }`, using `app_authentication_code(&user)` |
| Email | Read the last mailed code with `mail::fake().email_authentication_code(&user)` |
| Recovery code | `{ "recovery_code": .. }` |

Authenticator codes use the secret in the user's row and the test clock. Freeze time to check rejection of an accepted code and earlier periods, then travel to the next period for another valid code. Recovery codes also work once, including concurrent attempts. The sixth challenge answer within a minute is rate-limited.

Challenge routes sit outside the tenant. Success continues to the user's default tenant. Test passkey ceremonies with a virtual authenticator in a [browser](browser-tests.md).

## Confirm the password

For an action requiring [password confirmation](../users-and-access/password-confirmation.md), `with_password_confirmed(&user)` from `ConfirmsPasswords` seeds confirmation for that user at the test clock's time.

Without confirmation, an Inertia visit redirects to `/admin/confirm-password` and a JSON request returns `423`. Check successful execution with confirmation, then travel beyond the configured timeout and check that confirmation is required again. Confirmation for another user must not permit the run.

Test the confirmation form by posting `password`, or an enabled second-factor `code`, to `/admin/confirm-password`. Invalid input returns `422` on its field; success returns to the originating page. Check `PasswordConfirmed` and `PasswordConfirmationFailed` through the event fake.

## Impersonate a user

Run `ImpersonateAction` as an Inertia request. The response is `409` with a signed `x-inertia-location`; `impersonation_url()` reads it. Then check the flow:

1. Visit the link as the original user. It logs in the target user and redirects into the panel. `assert_impersonated_by(&admin)` checks the retained impersonator key; another user receives `403`.
2. Inspect `auth.impersonation.stopUrl`, which the banner uses to stop the session.
3. Send `DELETE /admin/impersonation`, then call `assert_not_impersonating()`.

To start a test inside an impersonation, use `acting_as(&staff).impersonated_by(&admin)`. Start and stop links use the panel's outer path; tenant panels route each user onward to their default tenant. The flow emits `ImpersonationStarted` and `ImpersonationStopped`.

## Change an email address

With [email-change verification](../users-and-access/email-change.md), saving the profile queues verification to the requested address and a reversal notice to the stored address. The stored address stays unchanged until verification.

Read these links through `EmailChangeLinks` on the mail fake:

- `email_change_verification_url("new@example.com")` returns the last verification link for that recipient. Visiting as the requesting user applies the address; another user receives `403`.
- `email_change_revert_url(&user)` returns the last reversal link. It restores the original address without a login and redirects to login.

Submit the [profile](../users-and-access/profile.md) with the requested email and current password, check the stored address before verification, then visit each link and inspect the record. Assert `EmailChangeRequested`, `EmailChanged` and `EmailChangeReverted` at their respective steps.

## Test the sign-up

For a panel with [registration](../users-and-access/registration.md), open `/admin/register` and check `Halogen/Auth/Register`. Post the guest's name, login, password, confirmation and any registration fields as JSON.

Success logs in the registered user and redirects into the panel, or to the verification prompt when `email_verification()` is enabled. `InvalidInput` from `register` returns `422` with field errors. The third registration within a minute from one address is rate-limited. Assert the `Registered` event.

In a tenant panel, registration alone creates no membership. Without a tenant-registration page, a user with no tenant receives the waiting page with `403`.

## Test what a guest reaches

```rust,no_run,test_harness {title="tests/guests.rs"}
use app::admin::resources::OrderResource;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_guest_is_sent_to_the_login(app: Application) -> laravel::Result<()> {
    app.halogen()
        .index::<OrderResource>()
        .await
        .assert_redirect_to("/admin/login");
    Ok(())
}
```

On a panel with [guest access](../users-and-access/guest-access.md), test policy-authorized list and View requests without `acting_as`. Their props have `auth.user: null`, `canCreate: false`, no table actions, and navigation limited to accessible pages.

Other guest requests and denied reads redirect to login; requests expecting JSON receive the refusal directly. Tenant panels do not support guest access.

## See also

- Guide: [Multi-factor authentication](../users-and-access/mfa.md)
- Guide: [Impersonate a user](../users-and-access/impersonation.md)
- Guide: [Test authorization](authorization.md)
- Reference: [`halogen::testing`](reference.md#the-prelude)
