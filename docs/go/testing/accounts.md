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

An account flow takes several requests from one browser. Send them from one [test client](set-up.md)'s browser, which keeps its cookies: `client.Client.NewBrowser().WithoutRedirects()`. A test of anything behind the login starts past the flow instead.

## Pass the multi-factor challenge

Staff with a second factor reach the orders only once they pass its challenge. `halogentest.WithMultiFactorChallengePassed` gives a request's context the user and the passed challenge:

::include[../../../go/examples/shop/docs/testing/accounts/tests/orders_test.go#testing/accounts/1]{meta='title="tests/orders_test.go"'}

With `client.ActingAs` alone, the same request redirects to the challenge, or to the set-up in a panel that requires a factor of a user who has none. [Resource smoke tests](smoke-tests.md) and the HTTP cases pass the challenge for you.

## Answer the challenge

To test the challenge itself, post the login and the answer to `/admin/multi-factor-authentication/challenge` from one browser.

- For an authenticator app, freeze the clock and read the code with `halogentest.AppAuthenticationCode(t, ctx, &user)`. Answer with it twice, then move the clock by 30 seconds for the next one.
- For email, open the challenge, which mails the code, and read it with `halogentest.EmailAuthenticationCode(t, emails, &user)`.
- Answer with one `recovery_code` from two browsers at once. One of them passes.
- For a passkey, add one with a `halogentest.FakeAuthenticator`, open the challenge at `?provider=passkey` and sign its `passkeyOptions` prop.

`NewFakeAuthenticator` returns a device with one passkey, and `NewFakeAuthenticatorWithID` another device's. It adds the passkey, then answers with it:

| Step | Request | What the device does |
|---|---|---|
| Add the passkey, with the [password confirmed](#confirm-the-password) | Post `name` and `credential` to `/admin/multi-factor-authentication/passkeys` | `Create(t, ctx, options)` signs the options of `GET /admin/multi-factor-authentication/passkeys/create` |
| Answer the challenge | Post `provider`, which is `passkey`, and `code` | `Get(t, ctx, options, counter)` signs the prop, with a `counter` that grows at each use |
| Sign in from the login page, with a [passkey login](../../users-and-access/mfa.md#sign-in-with-a-passkey) | Post `credential` and `remember` to `/admin/login/passkey` from the browser that asked for the options | `Get(t, ctx, options, counter)` signs the options of `GET /admin/login/passkey` |

It signs for the address in `APP_URL`, as the panel asks, and keeps the user's handle with the passkey, as a device does. Read the options as `jsontext.Value`, with `response.JSON[jsontext.Value]()` and `page.Prop[jsontext.Value]("passkeyOptions")`. The browser's own prompt and its autofill need a [browser test](browser-tests.md).

The sixth answer in a minute gets a `429`. In a panel with tenants the challenge keeps its path outside the tenant, and a right answer leads to the user's default tenant.

## Confirm the password

An action that [asks for the password again](../../users-and-access/profile.md#password-confirmation), and every change of a second factor, redirects an Inertia visit to `/admin/confirm-password` and answers JSON with a `423`. Post the password there with `halogentest.ConfirmPassword(browser, "/admin", "password")`, or a factor's `provider` and `code`, or a `recovery_code`. Check for a `422` after a wrong answer, and check that the action runs after a right one. The [security events](../../reference/events.md) `accounts.PasswordConfirmed` and `accounts.PasswordConfirmationFailed` record each answer.

`halogentest.WithPasswordConfirmed(client.ActingAs(&user), &user)` starts a session that confirmed at the test's time. Move the clock past the timeout and check that the panel asks again. A session confirmed as one user doesn't let another through.

`client.ActingAs` starts a session without a login. To test what a [login stands for](../../users-and-access/profile.md#what-counts-as-a-confirmation), such as the set-up that the panel requires, post the login form from the same browser.

## Impersonate a user

Run the impersonation action with the `X-Inertia` header, and open the signed link that `halogentest.ImpersonationURL` reads from the answer. `halogentest.AssertImpersonating` checks whom the page shows and where the banner's stop link goes. The link is a `403` to anyone else.

Send `DELETE /admin/impersonation` from that browser and check `halogentest.AssertNotImpersonating`. Each switch dispatches its event, which `halogentest.AssertSecurityEvent` finds in Laravel Go's event fake. To start in the middle of an impersonation, use `halogentest.ImpersonatedBy`.

## Change an email address

Submit the profile with another address. `halogentest.EmailChangeLinks(t, emails, old, next)` checks that both addresses got their mail, and returns the link that verifies the change and the one that reverts it.

The stored address stays until the user who asked opens the first link. Another user gets a `403`. Open the second link as a guest, and check that the old address is back and that the guest lands on the login page. `EmailChangeRequested`, `EmailChanged` and `EmailChangeReverted` are events of their own.

## Test the sign-up

In a panel with [registration](../../users-and-access/registration.md), open `/admin/register` and check the component `Halogen/Auth/Register`. Submit the form, then check the stored user, the `accounts.Registered` event and the redirect to the panel or to the verification prompt.

A `*web.InputError` from your function is a `422` on its field. The third sign-up from one network in a minute is refused with the time to wait.

## Test what a guest reaches

A request without a user is a guest's. Shop sends it from the orders to the login page:

::include[../../../go/examples/shop/docs/testing/accounts/tests/guests_test.go#testing/accounts/2]{meta='title="tests/guests_test.go"'}

In a panel with [guest access](../../users-and-access/authorization.md#guest-access), open each public list and View page. Check that `auth.user` is null, that the navigation lists public pages alone, and that a guest's write is refused. Read the props too, since a guest receives every value in them.

## See also

- How-to: [Configure multi-factor authentication](../../users-and-access/mfa.md)
- Explanation: [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety)
- Testing: [Smoke-test every resource](smoke-tests.md)
- Testing: [Test authorization](authorization.md)
