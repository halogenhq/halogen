---
title: Test account flows
description: Pass or answer the multi-factor challenge, confirm a password, impersonate a user, change an email address, sign up, and check what guests reach.
type: how-to
related:
  - users-and-access/mfa
  - users-and-access/password-confirmation
  - users-and-access/impersonation
  - users-and-access/email-change
prerequisites:
  - testing
---

Test the account pages and the steps a panel asks of a user beyond their login, with helpers that seed the session where a flow leaves its mark, or read the links a flow mails.

Before you start: [Set up tests](set-up.md). Each flow dispatches its [security events](events-and-notifications.md#assert-a-security-event), which `assert_security_event` reads: `Registered`, `EmailChangeRequested`, `EmailChanged`, `EmailChangeReverted`, `PasswordConfirmed`, `PasswordConfirmationFailed`, `ImpersonationStarted` and `ImpersonationStopped`.

## Pass the multi-factor challenge

The framework's `acting_as` logs a user in without the panel's login, and so without its [multi-factor challenge](../users-and-access/mfa.md), which the panel's pages then ask of a user who turned a second factor on. `with_multi_factor_challenge_passed(&user)`, from `PassesMultiFactorChallenges`, seeds the request's session as the challenge leaves it:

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

When most of your users have a second factor, fold `acting_as` and the challenge into one helper of your test crate. `assert_resource_smoke` passes the challenge for each of its users by itself.

## Answer the challenge

A test of the challenge itself logs in with the password, then answers it at `POST /admin/multi-factor-authentication/challenge` with the login's cookies:

- `app_authentication_code(&user)` computes the code that the user's authenticator app shows at `laravel::now()`, from the secret stored in their row, which the request sends as `{ "provider": "app", "code": .. }`;
- `email_authentication_code(&user)`, from `EmailAuthenticationCodes` on `mail::fake()`, reads the last code that the challenge mailed to the user;
- a recovery code goes as `{ "recovery_code": .. }`.

A code passes once: a second request with the same code fails, and so does a recovery code sent twice, even by two requests at once. With the clock frozen by `app.freeze_time()`, a code that passed and the code of the period before it fail, while the next period's passes, which `app.travel(..)` reaches. The sixth answer in a minute waits, even when it is right. The challenge belongs to the panel, before any tenant, so a login that passes it goes on to the user's default tenant.

A passkey's ceremony needs an authenticator, which a feature test doesn't have: test it in a [browser test](browser-tests.md).

## Confirm the password

An action that [requires a password confirmation](../users-and-access/password-confirmation.md) runs only for a session that confirmed it's its user within the panel's timeout. `with_password_confirmed(&user)`, from `ConfirmsPasswords`, seeds the session as the confirm page leaves it, at the clock's time:

- without it, a run sent as a visit, with the `x-inertia: true` header, redirects to `/admin/confirm-password`, which `assert_redirect_to` checks, and a run that expects JSON answers `423`;
- with it, the run goes through, until `app.travel(..)` moves past the timeout and the user must confirm again;
- a confirmation counts for its own user alone, so a session that confirmed another user's runs nothing.

The confirm page takes `POST /admin/confirm-password` with the `password`, or, for a user with a second factor on, the `code` of one they turned on. A wrong answer is a `422` on that field, and a right one returns to the page the action ran from.

## Impersonate a user

`ImpersonateAction`'s run answers an Inertia request with `409` and a signed link in `x-inertia-location`, where the switch happens, and `impersonation_url()`, from `AssertsImpersonation`, reads it from the response. Then:

1. A visit to the link by the user who ran the action logs the other user in and redirects into the panel, and `assert_impersonated_by(&admin)` checks that the session keeps the impersonator's key. Anyone else who opens the link gets `403`.
2. Each page of the impersonation carries `auth.impersonation.stopUrl`, which the banner posts to, as `equals("auth.impersonation.stopUrl", "http://localhost/admin/impersonation")` reads.
3. `DELETE /admin/impersonation` stops it, and `assert_not_impersonating()` checks that the key is gone.

To start a request inside an impersonation without running the action, `impersonated_by(&admin)`, from `ImpersonatesUsers`, seeds the session as the link leaves it: `app.get("/admin").acting_as(&staff).impersonated_by(&admin)`. The link and the stop are the panel's own, so in a panel with tenants they lead to the panel's path, from which each user goes on to their default tenant.

## Change an email address

With [email change verification](../users-and-access/email-change.md), the profile's save queues two emails and keeps the old address. `EmailChangeLinks` reads their links from `mail::fake()`:

- `email_change_verification_url("new@example.com")` is the last link queued to the new address. A visit to it as the user makes the address theirs and redirects into the panel, and another user who opens it gets `403`;
- `email_change_revert_url(&user)` is the last notice's link to the user's address. A visit to it, which needs no login, puts the old address back and goes to the login page.

So a test submits the [profile](../users-and-access/profile.md) with the new address and the current password, checks that the stored address is still the old one, visits the verification link as the user, and checks the new address and the `EmailChanged` event.

## Test the sign-up

A panel with [registration](../users-and-access/registration.md) answers `GET /admin/register` with its sign-up page, `Halogen/Auth/Register`, and `POST /admin/register` with the guest's name, login, password, its confirmation and the page's own fields as JSON. A sign-up logs the new user in and redirects into the panel, or to the email verification prompt with `email_verification()`. An `InvalidInput` that the page's `register` returns, such as a login that is taken, answers `422` with that field's error. The third sign-up in a minute from one address waits, as the login does.

In a panel with tenants, a new user belongs to no tenant until someone adds them to one: without a page that registers a tenant, the panel answers them with a `403` page that says they wait for one.

## Test what a guest reaches

A request without `acting_as` is a guest's, which the panel sends to its login page:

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

On a panel with [guest access](../users-and-access/guest-access.md), `index` and `show` reach the lists and View pages that the resource's policy opens to guests, and `assert_halogen()` reads them as any other page: `auth.user` is `null`, the table offers no action, `canCreate` is `false`, and `panel.navigation` lists what a guest may open. Every other request of a guest, and a list or record the policy refuses them, redirects to the login page, while a guest's request that expects JSON gets the refusal itself. A panel with tenants has no guest access, since its pages answer under a tenant that a guest doesn't belong to.

## See also

- Guide: [Multi-factor authentication](../users-and-access/mfa.md)
- Guide: [Impersonate a user](../users-and-access/impersonation.md)
- Guide: [Test authorization](authorization.md)
- Reference: [`halogen::testing`](reference.md#the-prelude)
