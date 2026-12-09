---
title: Users and access
description: Choose who may enter a panel and configure login, account pages, second factors, social login, guest reads and impersonation.
type: concept
related:
  - users-and-access/panel-access
  - users-and-access/auth-pages
  - users-and-access/mfa
  - users-and-access/policies
  - core-concepts/authorization
prerequisites:
  - core-concepts/authorization
---

Shop’s panel serves its team: admins manage the store and staff ship orders. You choose who may enter, how they log in and which account features they use. Resource and page policies then decide what each person may do.

```mermaid
flowchart LR
    Login[Credentials] --> Access[Panel access rule]
    Access --> Factor[Second factor when enabled]
    Factor --> Verification[Verified email when required]
    Verification --> Enrollment[Factor set-up when required]
    Enrollment --> Policy[Resource or page policy]
```

Login checks the credentials and panel access rule before asking for an enabled second factor.
Later protected requests check panel admission, email verification, the session’s second factor and required factor set-up before the resource or page policy.

## The user model types the panel

`Panel<User>` uses `app::models::User` throughout the panel. Policies and user closures receive that type. Account features require traits on the same model. For example, authenticator codes require `HasAppAuthentication`; its derive checks that the model has the required columns.

Users log in through Laravel for Rust's session guard, with the model's login field, the email address in Shop, and their password. Logging in to the panel logs them in to your application too, since both use the same session.

## The panel's access rule

`Panel::new` takes a policy method that reads the user and no record, and decides who may use the panel at all:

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

Each logged-in request checks the access rule again. Withdrawing access takes effect on the user's next request. Each resource's [policy](policies.md) then decides what they may do there. [Decide who may use a panel](panel-access.md) covers admission; [Authorization](../core-concepts/authorization.md) explains how the checks fit together.

## The account pages and flows

The login page is enabled by default. Account features are opt-in; some also need a page type or user-model trait:

- password reset and email verification, beside the login;
- a sign-up page for guests;
- a profile, where users change their name, their address and their password, and turn second factors on;
- verified email changes, a second factor, social login, a password confirmation before sensitive actions, and impersonation for admins.

A panel can also open the lists and View pages of some resources to visitors who haven't logged in, under policies that take `Option<&User>`.

## Guides

- [Decide who may use a panel](panel-access.md)
- [Login, password reset and email verification](auth-pages.md)
- [Write your own login page](custom-login.md)
- [Let users sign up](registration.md)
- [Profile and account page](profile.md)
- [Verify email changes](email-change.md)
- [Social login](social-login.md)
- [Multi-factor authentication](mfa.md)
- [Ask for the password again](password-confirmation.md)
- [Impersonate users](impersonation.md)
- [Open pages to guests](guest-access.md)

## Reference

- [Policy methods](policies.md): every policy method Halogen calls, its arguments and when.
- [Events](../reference/events.md): the security events that the account flows dispatch.
- [Test account flows](../testing/accounts.md): logging in, challenges, confirmations and impersonation in tests.
