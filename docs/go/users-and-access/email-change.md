---
title: Verify email changes
description: Keep a team member's sign-in address until they verify its replacement and let the original recipient cancel or reverse the change.
type: how-to
related:
  - users-and-access/email-verification
  - users-and-access/password-reset
  - users-and-access/profile
  - testing/accounts
prerequisites:
  - users-and-access
filament: emailChangeVerification
---

When Olivia changes her email on her profile, she can still sign in with her original address. Shop sends a verification link to the proposed address and a way to undo the change to the original one.

## Enable the flow and model contract

Call `Panel.EmailChangeVerification` and register the profile page on the same [panel](index.md). The panel supplies both signed routes.

::include[../../../go/examples/shop/docs/users-and-access/email-change/admin/panel.go#users-and-access/email-change/1]{meta='title="admin/panel.go"'}

Shop's `User` already implements Laravel for Go's [`auth.MustVerifyEmail`](email-verification.md#enable-the-verified-address-gate) and [`mail.Recipient`](password-reset.md). Add `ChangeEmail` to satisfy `accounts.HasEmailChangeVerification`, from Halogen's `halogenhq.dev/halogen/accounts`. Both routes use `auth.ModelUsers` from Laravel for Go to load the account by its authentication key.

::include[../../../go/examples/shop/models/accounts.go#users-and-access/email-change/2]{meta='title="models/accounts.go"'}

A panel with the flow over a user type without the method fails its boot:

```text
halogen: EmailChangeVerification needs a user implementing accounts.HasEmailChangeVerification
```

Keep a unique index on `users.email`. Two people can request the same address before either verifies it.

## Request verification from the profile

Use `CurrentPassword` to check a supplied password. Require it in the submit handler when the address differs, check that the address is available and pass it to `accounts.RequestEmailChange`. The name can change immediately.

::include[../../../go/examples/shop/docs/users-and-access/email-change/admin/profile.go#users-and-access/email-change/3]{meta='title="admin/profile.go"'}

The helper accepts only the signed-in user's account. It runs in a request of the panel. Without the panel setting it returns `halogen: RequestEmailChange needs the panel's EmailChangeVerification`.

A user can request two changes per minute on a panel. Run a queue worker to deliver the messages. The helper returns any error from queuing either message and dispatches `accounts.EmailChangeRequested` once both are queued.

## Verify or reverse the address

Each signed link identifies the account and both addresses. The two routes share limits of six visits per minute per network, an IPv4 address or an IPv6 `/64`, and six per user.

| Link | Who can open it | Result |
|---|---|---|
| Verify, valid for 60 minutes | The signed-in account that requested the change | Saves the replacement as verified, dispatches `accounts.EmailChanged` and returns to the panel. |
| Revert, valid for 24 hours | The original recipient, even when signed out | Blocks a pending change or restores the original address, dispatches `accounts.EmailChangeReverted` and redirects to login. |

Verification requires the original address to still match. A blocked or already used verification link shows a failure message and leaves the account unchanged. A different signed-in user gets `403`, as does a request with an expired signature.

## Test both links

Sign in through the login form so each profile visit reads the account from storage. `halogentest.EmailChangeLinks` checks the recipients in the mail fake and returns both signed paths. Use a separate browser for the original recipient.

::include[../../../go/examples/shop/docs/users-and-access/email-change/admin/profile_test.go#users-and-access/email-change/4]{meta='title="admin/profile_test.go"'}

Also open the reversal link first. Following the verification link afterwards must leave the original address in place. Check that a missing or incorrect password queues no verification message.

## See also

- How-to: [Ask for the password again](password-confirmation.md)
- Testing: [Test account flows](../testing/accounts.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
