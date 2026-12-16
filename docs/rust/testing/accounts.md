---
title: Test account flows
description: Exercise challenges, passkeys, confirmations, impersonation, email verification and guest access.
type: how-to
related:
  - testing/index
  - users-and-access/mfa
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - testing/set-up
---

Use a [test application](set-up.md) to exercise each account route with the cookies from the response before it. For tests that start after sign-in, prepare the session directly.

## Pass the multi-factor challenge

The order list needs a staff member who has passed the challenge. Import both testing preludes and send the request with `acting_as_past_challenge`, which acts as the user with the session that a passed challenge leaves.

::include[../../../rust/examples/shop/docs/testing/tests/samples/accounts.rs#testing/accounts/1]{meta='title="tests/orders.rs"'}

The test checks that staff reach the Index component. `acting_as` alone sends the user to the challenge once they have a second factor, or to its set-up when the panel requires one. [Resource smoke tests](smoke-tests.md) and the HTTP cases prepare that session for you.

## Answer the challenge

To test the challenge itself, sign in with a user who has a second factor. Carry the login cookies into a post to `/admin/multi-factor-authentication/challenge`.

- For an authenticator app, freeze time and generate a code with `app_authentication_code`. Try the code twice, then advance the clock into the next period.
- For email, read `email_authentication_code` from the mail fake.
- Submit `recovery_code` twice. Only one request can spend it, even if both arrive together.
- For a passkey, register a `FakeAuthenticator`'s credential. Read the `passkeyOptions` prop of the challenge at `?provider=passkey`, and post `{ "provider": "passkey", "code": .. }` with `authenticator.get(&options, 1)` as the code. It needs the `testing` and `passkeys` features.

`FakeAuthenticator::new()` holds one passkey with a fixed key, and `with_id(id)` names its credential. `create(&options)` returns what `navigator.credentials.create` returns for the options that the panel's `/admin/multi-factor-authentication/passkeys/create` answers, and you post it to `/admin/multi-factor-authentication/passkeys` with a name. Both requests need a [confirmation](#confirm-the-password), as every change of a factor does. `get` signs an assertion with a counter that grows with each use. Both sign for the relying party of `APP_URL`, as the panel's passkeys do. Exercise the browser's own prompt in a [browser test](browser-tests.md).

Check the rate limit on the sixth attempt in a minute. On a tenant panel the challenge runs outside the tenant path. Success takes the user to their default tenant.

## Confirm the password

A protected Inertia visit redirects to `/admin/confirm-password` when confirmation is missing. A JSON request returns `423`. Submit a password, or an enabled factor's code or recovery code. Check for `422` on invalid input and a return to the original page on success. Inspect the [confirmation events](../reference/events.md).

Use `with_password_confirmed(&user)` to set the confirmation time, on a request that runs a protected action or changes a second factor. Advance past the timeout and check that the panel asks again. Try a different user in the same session too.

`acting_as` starts a session without a login. To test what a [login stands for](../users-and-access/password-confirmation.md#what-counts-as-a-confirmation), such as the set-up that the panel requires, post the login form and carry its cookies.

## Impersonate a user

Run `ImpersonateAction` as an Inertia request. Visit the signed `impersonation_url()` as the original user and check `assert_impersonated_by`. A different user must fail. Send `DELETE /admin/impersonation` and check `assert_not_impersonating`.

Both routes use the outer panel path and emit security events. Check the default tenant after each switch. To start inside an impersonation, combine `acting_as` with `impersonated_by`.

## Change an email address

Submit the profile, then check both mail recipients. Read `email_change_verification_url` from the message to the requested address and `email_change_revert_url` from the one to the stored address. `ReadsEmailChangeLinks` gives the mail fake both.

The stored address stays in place until the requesting user verifies the change. Another user gets `403`. Visit the reversal link as a guest and check the restored address and the login redirect. Assert the request, change and reversal events separately.

## Test the sign-up

On a panel with registration, open `/admin/register` and check `Halogen/Auth/Register`. Submit the required fields and check `Registered`, the authentication and the redirect into the panel or to verification. Expect `422` for `InvalidInput` and a rate limit on the third registration per address in a minute.

Registration creates no tenant membership. Without tenant registration, a user without a tenant sees the waiting page with `403`.

## Test what a guest reaches

Leave out `acting_as`. Shop redirects an anonymous visit to the order list to its login page.

::include[../../../rust/examples/shop/docs/testing/tests/samples/accounts.rs#testing/accounts/2]{meta='title="tests/guests.rs"'}

On a panel with guest access, open each public list and View page. Check that `auth.user` is null, that navigation follows access and that guests can't create records or run table actions. Check denied JSON requests by status. Tenant panels can't take guest access.

## See also

- **How-to** [Configure multi-factor authentication](../users-and-access/mfa.md)
- **Explanation** [Types, boot checks and request checks](../concepts/type-safety.md)
- **Testing** [Smoke-test every resource](smoke-tests.md)
- **Reference** [Testing helpers and assertions](reference.md)
