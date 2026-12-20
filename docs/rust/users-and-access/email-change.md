---
title: "Verify email changes"
description: Verify a replacement address before storing it and let the original address block or reverse the change.
type: how-to
related:
  - users-and-access/profile
  - users-and-access/login
  - reference/events
  - testing/accounts
prerequisites:
  - users-and-access/profile
filament: emailChangeVerification
---

Keep the original email on the account until the user verifies its replacement. Give the original inbox a link to block or reverse the change. Start with a [profile](profile.md) that checks the current password.

## Enable the flow and model contract

Register `ProfilePage` and call `Panel::email_change_verification` alongside your renderer.

::include[../../../rust/examples/shop/docs/users-and-access/src/email_change.rs#users-and-access/email-change/1]{meta='title="src/admin/mod.rs"'}

Keep the [mail address conversion](email-verification.md#enable-the-verified-address-gate) on `User`. The model also needs `MustVerifyEmail` and `halogen::auth::HasEmailChangeVerification`. The latter supplies two async methods.

::include[../../../rust/examples/shop/docs/users-and-access/src/email_change.rs#users-and-access/email-change/2]{meta='title="src/models/user.rs"'}

`change_email` updates the email and verification timestamp together. `find_for_email_change` looks up the account by ID for a reversal link that works without a session. Keep a unique database index on email to cover concurrent changes.

## Request verification from the profile

Use the following `submit` method in `ProfilePage`. It takes the authenticated `&User` and a validated `Profile`. The example imports the input from `crate::admin::pages`. If you define it in this module, use that local type directly.

::include[../../../rust/examples/shop/docs/users-and-access/src/email_change.rs#users-and-access/email-change/3]{meta='title="src/admin/pages/profile.rs"'}

The form's `current_password()` rule checks the supplied password. When the email differs, `submit` requires a value and checks uniqueness, excluding the user's row. It calls `halogen::auth::request_email_change` and saves the name without waiting for verification.

The helper queues a verification link for the replacement address and a reversal link for the original. Run a worker for both. Queue failures reach the request. Each user may request two changes per minute. Calling the helper without the feature reports `` `request_email_change` needs the panel's `email_change_verification()` ``.

## Verify or reverse the address

Both signed links carry the user key and both addresses. The two routes share limits of six openings per minute per network, an IPv4 address or an IPv6 `/64`, and six per user.

| Link | Lifetime | Result |
|---|---|---|
| Verification | 60 minutes | Saves the replacement as verified if the original still matches and the change remains unblocked |
| Reversal | 24 hours | Blocks a pending change or restores the original after verification |

Verification requires the intended signed-in user. A different user gets `403`. A blocked or reused verification link gives invalid-link feedback. Reversal requires no login and leads to the login page with the retained address.

Listen for `EmailChangeRequested`, `EmailChanged` and `EmailChangeReverted` to track the transitions.

## Test both links

Fake mail and events. Submit `ProfilePage` as Olivia with the current password, then read the account before opening the link from `email_change_verification_url`.

::include[../../../rust/examples/shop/docs/users-and-access/tests/samples/email_change.rs#users-and-access/email-change/4]{meta='title="tests/profile.rs"'}

The test checks that the address changes only after Olivia follows the link. It also verifies the redirect to `/admin` and the actor on `EmailChanged`. Test reversal before and after verification separately. Include expired links and a different signed-in user.

## See also

- **Explanation** [Users and access](index.md)
- **Reference** [Security events](../reference/events.md)
- **Testing** [Test account flows](../testing/accounts.md)
