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

Use a [test application](set-up.md) to exercise each account route with the cookies from the preceding response. For tests that start after sign-in, prepare the session directly.

## Pass the multi-factor challenge

The order list needs an authenticated staff member. Import both testing preludes, pass the user to `acting_as` and mark the challenge complete for that same user.

::include[../../../rust/examples/shop/docs/testing/tests/samples/accounts.rs#testing/accounts/1]{meta='title="tests/orders.rs"'}

This checks that staff reach the Index component with a completed session. [Resource smoke tests](smoke-tests.md) prepare that session for you.

## Answer the challenge

To test the challenge itself, sign in with a user who has a second factor. Carry the login cookies into a post to `/admin/multi-factor-authentication/challenge`.

- For an authenticator app, freeze time and generate a code with `app_authentication_code`. Try the code twice, then advance the clock into the next period.
- For email, read `email_authentication_code` from the mail fake.
- Submit `recovery_code` twice. Only one request can consume it, even if both arrive together.
- For a passkey, use a virtual authenticator in a [browser test](browser-tests.md).

Check the rate limit on the sixth attempt in a minute. On a tenant panel the challenge runs outside the tenant path. Success takes the user to their default tenant.

## Confirm the password

A protected Inertia visit redirects to `/admin/confirm-password` when confirmation is missing. A JSON request returns `423`. Submit a password or an enabled factor code. Check for `422` on invalid input and a return to the original page on success. Inspect the [confirmation events](../reference/events.md).

Use `with_password_confirmed(&user)` to set the confirmation time. Advance past the timeout and check that the panel asks again. Try a different user in the same session too.

## Impersonate a user

Run `ImpersonateAction` as an Inertia request. Visit the signed `impersonation_url()` as the original user and check `assert_impersonated_by`. A different user must fail. Send `DELETE /admin/impersonation` and check `assert_not_impersonating`.

Both routes use the outer panel path and emit security events. Check the default tenant after each switch. To start inside an impersonation, combine `acting_as` with `impersonated_by`.

## Change an email address

Submit the profile, then check both mail recipients. Read `email_change_verification_url` from the message to the requested address and `email_change_revert_url` from the one to the stored address.

The stored address stays in place until the requesting user verifies the change. Another user gets `403`. Visit the reversal link as a guest and check the restored address and login redirect. Assert the request, change and reversal events separately.

## Test the sign-up

On a panel with registration enabled, open `/admin/register` and check `Halogen/Auth/Register`. Submit the required fields and check `Registered`, authentication and the redirect into the panel or to verification. Expect `422` for `InvalidInput` and a rate limit on the third registration per address in a minute.

Registration creates no tenant membership. Without tenant registration, a user without a tenant sees the waiting page with `403`.

## Test what a guest reaches

Leave out `acting_as`. Shop redirects an anonymous visit to the order list to its login page.

::include[../../../rust/examples/shop/docs/testing/tests/samples/accounts.rs#testing/accounts/2]{meta='title="tests/guests.rs"'}

On a panel with guest access, open each public list and View page. Check that `auth.user` is null, navigation reflects access and guests can't create records or run table actions. Check denied JSON requests by status. Tenant panels can't enable guest access.

## See also

- **Explanation** [Types, boot checks and request checks](../concepts/type-safety.md)
- **Testing** [Smoke-test every resource](../testing/smoke-tests.md)
- **Reference** [Testing helpers and assertions](../testing/reference.md)
