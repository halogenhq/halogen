---
title: Test account flows
description: Test challenges, passkeys, password confirmations, impersonation, email changes, sign-ups and guest access through a panel's own routes.
type: how-to
related:
  - testing/index
  - users-and-access/mfa
  - getting-started/how-it-works
prerequisites:
  - testing/set-up
---

An account flow takes several requests from one browser. Send each from a [test application](set-up.md) with the cookies of the response before it, `with_cookies_from(&response)`. A test of anything behind the login starts past the flow instead.

## Pass the multi-factor challenge

Staff with a second factor reach the orders only once they pass its challenge. Import both testing preludes and send the request with `acting_as_past_challenge`, which acts as the user with the session that a passed challenge leaves:

::include[../../../rust/examples/shop/docs/testing/tests/samples/accounts.rs#testing/accounts/1]{meta='title="tests/orders.rs"'}

With `acting_as` alone, the same request redirects to the challenge, or to the set-up in a panel that requires a factor of a user who has none. [Resource smoke tests](smoke-tests.md) and the HTTP cases pass the challenge for you.

## Answer the challenge

To test the challenge itself, post the login, then the answer to `/admin/multi-factor-authentication/challenge` with the login's cookies.

- For an authenticator app, freeze the clock and read the code with `app_authentication_code(&user)`. Answer with it twice, then move the clock by 30 seconds for the next one.
- For email, open the challenge, which mails the code, and read it with the mail fake's `email_authentication_code(&user)`.
- Answer with one `recovery_code` twice at once. One of the requests passes.
- For a passkey, add one with a `FakeAuthenticator`, open the challenge at `?provider=passkey` and sign its `passkeyOptions` prop. The fake needs the `testing` and `passkeys` features.

`FakeAuthenticator::new()` is a device with one passkey, and `with_id(id)` another device's. It adds the passkey, then answers with it:

| Step | Request | What the device does |
|---|---|---|
| Add the passkey, with the [password confirmed](#confirm-the-password) | Post `name` and `credential` to `/admin/multi-factor-authentication/passkeys` | `create(&options)` signs the options of `GET /admin/multi-factor-authentication/passkeys/create` |
| Answer the challenge | Post `provider`, which is `passkey`, and `code` | `get(&options, counter)` signs the prop, with a `counter` that grows at each use |
| Sign in from the login page, with a [passkey login](../../users-and-access/mfa.md#sign-in-with-a-passkey) | Post `credential` and `remember` to `/admin/login/passkey` with the cookies of the options' response | `get(&options, counter)` signs the options of `GET /admin/login/passkey` |

It signs for the origin of `APP_URL`, as the panel asks, and keeps the user's handle with the passkey, as a device does. The browser's own prompt and its autofill need a [browser test](browser-tests.md).

The sixth answer in a minute gets a `429`. In a panel with tenants the challenge keeps its path outside the tenant, and a right answer leads to the user's default tenant.

## Confirm the password

An action that [asks for the password again](../../users-and-access/profile.md#password-confirmation), and every change of a second factor, redirects an Inertia visit to `/admin/confirm-password` and answers JSON with a `423`. Post the password there, or a factor's `provider` and `code`, or a `recovery_code`. Check for a `422` after a wrong answer, and for the return to the original page after a right one. The [security events](../../reference/events.md) `PasswordConfirmed` and `PasswordConfirmationFailed` record each answer.

`with_password_confirmed(&user)` starts a session that confirmed at the test's time. Move the clock past the timeout and check that the panel asks again. A session confirmed as one user doesn't let another through.

`acting_as` starts a session without a login. To test what a [login stands for](../../users-and-access/profile.md#what-counts-as-a-confirmation), such as the set-up that the panel requires, post the login form and carry its cookies.

## Impersonate a user

Run `ImpersonateAction` as an Inertia request, and open the signed link that `impersonation_url()` reads from the answer, as the impersonator. `assert_impersonated_by` checks whom the session acts for. The link is a `403` to anyone else.

Send `DELETE /admin/impersonation` and check `assert_not_impersonating`. Both routes keep the panel's path outside the tenant, and each switch dispatches its security event. Check the default tenant after each switch. To start in the middle of an impersonation, combine `acting_as` with `impersonated_by`.

## Change an email address

Submit the profile with another address. `ReadsEmailChangeLinks` gives the mail fake `email_change_verification_url`, which reads the link from the mail to the new address, and `email_change_revert_url`, which reads the link from the mail to the stored one.

The stored address stays until the user who asked opens the first link. Another user gets a `403`. Open the second link as a guest, and check that the old address is back and that the guest lands on the login page. `EmailChangeRequested`, `EmailChanged` and `EmailChangeReverted` are events of their own.

## Test the sign-up

In a panel with [registration](../../users-and-access/registration.md), open `/admin/register` and check the component `Halogen/Auth/Register`. Submit the form, then check the stored user, the `Registered` event, the login and the redirect to the panel or to the verification prompt.

An `InvalidInput` from your `register` is a `422` on its field. The third sign-up from one network in a minute is refused with the time to wait.

A sign-up creates no tenant membership. In a panel with tenants and without tenant registration, a user without a tenant meets the waiting page with a `403`.

## Test what a guest reaches

A request without `acting_as` is a guest's. Shop sends it from the orders to the login page:

::include[../../../rust/examples/shop/docs/testing/tests/samples/accounts.rs#testing/accounts/2]{meta='title="tests/guests.rs"'}

In a panel with [guest access](../../users-and-access/authorization.md#guest-access), open each public list and View page. Check that `auth.user` is null, that the navigation lists public pages alone, and that a guest can't create a record or run a table action. Read the props too, since a guest receives every value in them.

## See also

- **How-to** [Configure multi-factor authentication](../../users-and-access/mfa.md)
- **Explanation** [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety)
- **Testing** [Smoke-test every resource](smoke-tests.md)
- **Reference** [Testing helpers and assertions](reference.md)
