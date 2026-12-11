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

Panel access starts with the session guard's user model. `Panel<User>` uses that identity for admission, policies, account forms and actions.

Choose who may enter before enabling self-service account flows. Password login proves credentials; the panel rule decides admission. Resource and action policies then decide what the admitted user may read or change.

## Configure the account area

Shop registers a profile and password recovery on its panel:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;

use crate::admin::pages::ProfilePage;
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .password_reset()
        .profile::<ProfilePage>()
}
# fn main() {}
```

A profile provides account details and password changes. Optional second factors, verified email changes and client access controls add their own sections and user-model bounds.

## Why it works this way

Like Filament, Halogen combines panel entry with resource policies. Typed Rust user models make feature requirements explicit: mail-based flows need an address conversion, verification needs `MustVerifyEmail`, and second factors require storage traits.

The session guard remains the application's guard. A user signed in elsewhere still passes the panel's access, verified-address and second-factor gates. A navigation item is a route into the workflow, not its access boundary.

Read [policies and scopes](../concepts/authorization.md) before deciding record access. Tenant membership adds a further boundary in [Tenant boundaries](../tenancy/index.md).

## Guides

- [Decide who may use a panel](panel-access.md)
- [Configure login](login.md)
- [Let users reset a password](password-reset.md)
- [Require verified email addresses](email-verification.md)
- [Customize account forms](customize-auth-pages.md)
- [Let users sign up](registration.md)
- [Provide a profile and account page](profile.md)
- [Verify email changes](email-change.md)
- [Connect social login](social-login.md)
- [Configure multi-factor authentication](mfa.md)
- [Ask for the password again](password-confirmation.md)
- [Impersonate users](impersonation.md)
- [Open pages to guests](guest-access.md)

## Reference

- [Policy methods](policies.md)


## See also

- How-to: [Test account flows](../testing/accounts.md)
- How-to: [Configure tenant membership](../tenancy/set-up.md)
- Explanation: [Security](../concepts/security.md)
