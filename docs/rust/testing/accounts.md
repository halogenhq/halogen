---
title: Test account flows
description: Exercise challenges, confirmations, impersonation, email verification and guest access.
type: how-to
related:
  - testing/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - testing/set-up
---

Test authentication flows through their routes. Use session helpers when the test’s subject starts after authentication. Complete [test setup](set-up.md) first.

## Pass the multi-factor challenge

`acting_as` supplies identity; `with_multi_factor_challenge_passed(&user)` supplies a completed MFA session. Resource smoke tests perform both. Use this helper for protected domain behavior, and test the challenge separately.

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

## Answer the challenge

Post to `/admin/multi-factor-authentication/challenge` using the login response’s cookies. App codes come from `app_authentication_code`, email codes from the mail fake, and recovery input uses `recovery_code`. Freeze time to test replay rejection and travel to another period for a fresh app code.

Recovery codes work once, including concurrent requests. The sixth answer within a minute is limited. Challenge routes remain outside tenant context; success selects the default tenant. Passkeys need a browser virtual authenticator.

## Confirm the password

`with_password_confirmed(&user)` seeds confirmation at the test clock. Without it, protected Inertia requests redirect to `/admin/confirm-password`; JSON requests return `423`. Travel beyond the timeout and test that another user’s confirmation grants no access.

Exercise the form with a password or enabled factor code. Invalid input returns `422`; success returns to the originating page. Assert `PasswordConfirmed` and `PasswordConfirmationFailed` events.

## Impersonate a user

Run `ImpersonateAction` as Inertia and read the signed location with `impersonation_url()`. Visit it as the original user, check `assert_impersonated_by`, then stop with `DELETE /admin/impersonation` and `assert_not_impersonating`. Another user cannot use the link.

For a test starting inside impersonation, combine `acting_as` and `impersonated_by`. Start and stop routes use the outer panel path and emit their security events; tenant panels select each user’s default tenant.

## Change an email address

Profile submission queues verification to the requested address and reversal mail to the stored address. Assert that storage keeps the original address until verification. Read links through `email_change_verification_url` and `email_change_revert_url`.

Only the requesting user may verify; another user receives `403`. Reversal needs no login and redirects to login after restoring the address. Assert the requested, changed and reverted events at their corresponding steps.

## Test the sign-up

Open `/admin/register` and inspect `Halogen/Auth/Register`, then submit all required registration fields. Success authenticates and redirects into the panel or to email verification. `InvalidInput` returns `422`; the third registration per address within a minute is limited.

Assert `Registered`. Registration alone creates no tenant membership; without tenant registration, a user with no tenant receives the waiting page with `403`.

## Test what a guest reaches

Ordinary guest requests redirect to login. For guest-access panels, test allowed List and View requests without `acting_as`: `auth.user` is null, creation is unavailable, table actions are absent and navigation contains accessible pages. Denied JSON requests return their status directly. Guest access cannot share a tenant panel.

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

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Testing helpers and assertions](../testing/reference.md)
