---
title: "Users and access"
description: Choose panel admission and account flows around the session guard’s typed user model.
type: explanation
related:
  - users-and-access/panel-access
  - users-and-access/login
  - users-and-access/mfa
  - users-and-access/policies
  - concepts/authorization
prerequisites:
  - concepts/authorization
---

Start with the user model on your application's session guard. A `Panel<User>` passes that user to the panel's admission rule, account forms and [policies](../concepts/authorization.md).

Decide who belongs in the panel before offering sign-up. A correct password proves the user's identity. The panel still checks whether that person may enter. Each resource and action then checks what they may read or change.

## Configure the account area

Shop lets staff recover a forgotten password and manage their account after signing in. Import `ProfilePage` from `crate::admin::pages` and register it alongside `password_reset()` on the panel.

::include[../../../rust/examples/shop/docs/users-and-access/src/index.rs#users-and-access/index/1]{meta='title="src/admin/mod.rs"'}

The profile can hold account details and password changes. Add second factors, verified address changes or [client access](../../integrations/access.md) as your team needs them.

## Why it works this way

Like Filament, Halogen separates the decision to admit a user from decisions about records. Rust checks the model requirements of each account feature. Mail delivery needs an address conversion. Verification needs `MustVerifyEmail`. Second factors need storage for each method you offer.

Users signed in elsewhere in the application share the session guard. They still face the panel's admission, verified-address and second-factor checks. A [tenant panel](../tenancy/index.md) also checks membership in the selected tenant.

Removing a navigation link leaves the URL available. Put restrictions in the policy and test a direct request.

## Guides

- [Decide who may use a panel](panel-access.md) and test admission.
- [Configure login](login.md) and failed-attempt limits.
- [Let users reset a password](password-reset.md) by email.
- [Require verified email addresses](email-verification.md).
- [Customize account forms](customize-auth-pages.md) with typed input.
- [Let users sign up](registration.md) with a role you assign.
- [Provide a profile and account page](profile.md).
- [Verify email changes](email-change.md) before replacing the stored address.
- [Connect social login](social-login.md).
- [Configure multi-factor authentication](mfa.md) for your team.
- [Ask for the password again](password-confirmation.md) before sensitive work.
- [Impersonate users](impersonation.md) to investigate what they see.
- [Open pages to guests](guest-access.md) with read policies.

## Reference

[Policy methods](policies.md) lists the arguments Halogen passes and the points where it checks each ability.

## See also

- **How-to** [Test account flows](../testing/accounts.md)
- **How-to** [Configure tenant membership](../tenancy/set-up.md)
- **Explanation** [Security](../concepts/security.md)
