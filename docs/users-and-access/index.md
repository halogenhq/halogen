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

Choose who may enter your panel, how they prove their identity, and which account features they can use. In Shop, admins manage the catalog and staff handle orders. Both enter through the same panel; resource and page policies decide what each role can do inside it.

```mermaid
flowchart LR
    Login[Credentials] --> Access[Panel access rule]
    Access --> Factor[Second factor when enabled]
    Factor --> Verification[Verified email when required]
    Verification --> Enrollment[Factor set-up when required]
    Enrollment --> Policy[Resource or page policy]
```

Password login checks credentials and panel admission before challenging a user who has a second factor enabled. Protected requests check admission, required email verification, the session's second factor, and required factor enrollment before reaching the resource or page policy.

## The panel user

`Panel<User>` uses the same user model for login, policies and account features. Laravel for Rust's session guard authenticates that model, using its login field and password. Shop uses email addresses. The panel shares the application's session, so logging in through either signs the user into both.

Account features add requirements to this model. For example, authenticator codes need `HasAppAuthentication` and its storage columns. The derives check those column types at compile time.

## Admission and authorization

Give `Panel::new` a policy method that decides who may enter. This panel uses Shop's team access rule and provides password reset and a profile:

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

Admission runs again on each protected request, so withdrawing it takes effect on the next request. The resource's [policy methods](policies.md) then determine which records and operations the user can reach. [Authorization](../core-concepts/authorization.md) explains the relationship between these checks.

## Account features

The panel provides a login page by default. Enable password reset, email verification, registration, a profile, social login or second factors as your application needs them. Sensitive actions can ask for a recent identity confirmation. Authorized colleagues can impersonate users to investigate what they see.

Guest access opens resource lists and View pages under policies that accept an optional user. It gives visitors read access without an account.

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

- [Policy methods](policies.md): arguments, defaults and the requests that check each ability.
- [Events](../reference/events.md): account and security event payloads.
- [Test account flows](../testing/accounts.md): request helpers and assertions for account features.
