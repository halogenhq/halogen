---
title: Users and access
description: Decide who can enter a panel and which account tasks signed-in users can perform for themselves.
type: explanation
related:
  - users-and-access/panel-access
  - users-and-access/password-reset
  - users-and-access/email-verification
  - users-and-access/mfa
  - testing/authorization
prerequisites:
  - concepts/security
---

Shop's customers place orders, and only its team may open the admin panel. Three checks keep the two apart. The session guard says who the user is, the [panel's access rule](panel-access.md) says whether they may come in, and a resource's [policy](policies.md) says which orders they see and change.

## Configure the account area

Start from the access rule for `models.User`, then add what the team may do for themselves. Here a member recovers a forgotten password, and changes their own details and password on a profile page:

::include[../../../go/examples/shop/docs/users-and-access/index/admin/panel.go#users-and-access/index/1]{meta='title="admin/panel.go"'}

`NewPanel` takes the rule as a function of the policy, `policies.ViewPanel`, and asks it on every request. Every way in ends at that rule. `Registration` lets people create an account, and `SocialLogin` matches a provider's profile to a user, but neither admits anyone by itself. `GuestAccess` is the one exception, for lists and View pages that a resource's policy opens to visitors who aren't logged in. A write always needs a user.

## Why it works this way

A panel uses the application's own session guard. A user who logged in elsewhere in the application is the same user here, and still meets the panel's access rule, its [verified email](email-verification.md) and its second factors. Hiding a navigation link protects nothing, since the route answers without it, so [test the request](../testing/authorization.md) of someone who should be refused.

What an account feature needs, it asks of the user type. An address is verified through Laravel Go's `auth.MustVerifyEmail`. Halogen's own features name their needs as interfaces of the `accounts` package: `HasEmailChangeVerification` for a new address, `HasImpersonation` for impersonation, `HasSocialLogin` for social login. Go checks the last one as it compiles, and the panel checks the others when it boots.

`accounts` is also where the rest of an account feature's vocabulary lives: the pages that replace the panel's own, the second factors, the social providers, the impersonation action, and the events and mails of each flow. Its name keeps it apart from Laravel Go's `auth` in a file that imports both.

An authenticator app, emailed codes, a passkey or a provider of your own can stand as a [second factor](mfa.md), and a panel can require one of the users it names. A passkey can also [sign its user in](mfa.md#sign-in-with-a-passkey) with no password. A refund or another sensitive action can also [ask for the password again](password-confirmation.md), however long ago the login was.

## Guides

- [Decide who may use a panel](panel-access.md)
- [Configure login](login.md) and its limits
- [Let users reset a password](password-reset.md) by email
- [Require verified email addresses](email-verification.md)
- [Customize account forms](customize-auth-pages.md) with fields and checks of your own
- [Let users sign up](registration.md) with a role you assign
- [Provide a profile and account page](profile.md)
- [Verify email changes](email-change.md) before they replace the stored address
- [Connect social login](social-login.md)
- [Configure multi-factor authentication](mfa.md) for your team
- [Give clients scoped access](../../integrations/access.md) to act as a user, with a token or their consent
- [Ask for the password again](password-confirmation.md) before sensitive work
- [Impersonate users](impersonation.md) to see what they see
- [Open pages to guests](guest-access.md) under their policies

## Reference

[Policy methods](policies.md) lists what each ability receives and where the panel asks it. The [`accounts` package](https://pkg.go.dev/halogenhq.dev/halogen/accounts) and the [panel's setters](https://pkg.go.dev/halogenhq.dev/halogen#Panel) have their full signatures in the API documentation.

## See also

- Testing: [Test account flows](../testing/accounts.md)
- How-to: [Trace requests and audit security](../deployment/observability.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
