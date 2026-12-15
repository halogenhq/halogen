---
title: Users and access
description: Decide who can enter a panel and which account tasks signed-in users can perform for themselves.
type: explanation
related:
  - users-and-access/panel-access
  - users-and-access/password-reset
  - users-and-access/email-verification
  - testing/authorization
prerequisites:
  - concepts/security
---

Shop customers can place orders, but only the store team may enter the admin panel. The session guard identifies the user. The [panel ability](panel-access.md) decides who may enter. Resource policies then decide which orders each team member can see and change.

## Configure the account area

Start with the access rule for `models.User`. Shop lets a team member recover a forgotten password and visit a profile page to edit account details or change a password.

::include[../../../go/examples/shop/docs/users-and-access/index/admin/panel.go#users-and-access/index/1]{meta='title="admin/panel.go"'}

The panel takes its access ability as the policy's function, `policies.ViewPanel`, and calls it on each check. `Registration` lets people create an account. `SocialLogin` connects a provider's profile to an application user. Each flow still needs an admission rule. For a public catalog, `GuestAccess` lets resource policies admit guests to lists and View pages. Writes still require sign-in.

## Why it works this way

The panel uses the application's session guard. Even when someone signs in elsewhere, panel access, [email verification](email-verification.md) and configured second factors still apply. Removing a navigation link leaves the route reachable. [Test the request](../testing/authorization.md) as someone who should be refused.

Account features rely on the user model. Verifying an address uses Laravel for Go's `auth.MustVerifyEmail`. The features that Halogen adds come with interfaces of its `accounts` package, which the panel requires of its user type: `accounts.HasEmailChangeVerification` for verified email changes, `accounts.HasImpersonation` for impersonation and `accounts.HasSocialLogin` for social login. The model supplies the mail recipient, the method that saves a verified address and the lookup of a provider's profile. A panel with `SocialLogin` over a user type without that lookup doesn't compile.

The `accounts` package holds what your code configures, implements and reads: the second factors' settings, the sign-up page, the social providers, the impersonation action, the helpers that a profile or an action calls, and the events and mails of each flow. Its name keeps it apart from Laravel for Go's `auth` in an import. The flows themselves run inside the panel, which you configure with its setters.

A panel can offer an authenticator app or email codes as a second factor. For a sensitive operation such as a refund, an action can also [require recent confirmation](../actions/confirmation.md#ask-for-the-password-first).

## Guides

- [Decide who may use a panel](panel-access.md)
- [Let users reset a password](password-reset.md)
- [Require verified email addresses](email-verification.md)

## Reference

- [The accounts package](https://pkg.go.dev/halogenhq.dev/halogen/accounts)
- [Panel configuration](https://pkg.go.dev/halogenhq.dev/halogen#Panel)

## See also

- How-to: [Test authorization](../testing/authorization.md)
- How-to: [Trace requests and audit security](../deployment/observability.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
