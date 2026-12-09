---
title: Users and access
description: Who logs in to a panel, how they log in, and what each account page and flow gives them, from the login to impersonation.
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

A panel is for the people of your application who log in to it: Shop's panel is for its team, the admins who run the shop and the staff who ship the orders. This section covers how they get in, which pages they use to look after their own account, and how you decide who gets in at all.

![The login page of Shop's panel, with the email address, the password, Remember me and a Forgot password? link](/previews/users-and-access/login.png)

## The user model types the panel

A panel is typed by your user model: `Panel<User>` is a panel whose users are `app::models::User`. The type reaches every place a user appears, so a policy method takes `&User`, a closure that reads the user takes `&User`, and an account feature that needs something of the user is a trait the model implements. A panel that offers codes from an authenticator app compiles only once `User` derives `HasAppAuthentication`, and the error names the columns it needs.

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

The panel asks the rule again on every request of a logged-in user, so a user whose access you withdraw is out at their next click. Past the rule, each resource's [policy](policies.md) decides what the user may do there. [Decide who may use a panel](panel-access.md) covers the rule, and [Authorization](../core-concepts/authorization.md) the model behind both.

## The account pages and flows

The login page comes with every panel. Everything else is one builder call, and each adds its own pages under the panel's path, its throttles and its security events:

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
