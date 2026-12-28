# Users

Decide who may open your panel, and choose the login, account and store features your team needs.

## Introduction

This section is about the people who use your panel: how they log in, what each of them may do, and which records they see.

Your panel uses the users that your application already has. It takes the same user type that your session guard loads, as in `Panel<User>`. You say who may open the panel, then add the account pages that your team needs. Here, your team may also reset a forgotten password and edit their profile:

```rs title="src/admin/mod.rs" preview="The login form of the panel, with an Email address field, a Password field with a button that reveals it, and a Remember me checkbox."
.password_reset()
.profile::<pages::ProfilePage>()
```

You don't have to write a login page. Every panel comes with one, and a guest sees it before any protected page. You may also [open some pages to guests](authorization.md#guest-access), or use [your application's login page](login.md#using-your-applications-login-page) instead.

### Users in a table of their own

What the panel keeps for a user, such as a saved view, has a foreign key to the table of your users.

`halogen:install` reads the table and the type of the key from `User` in `src/models/user.rs`. If the model names a table of its own, as in `#[model(table = "members")]`, the migrations point there. A migration that you wrote before you moved your users still points at `users`, so change its foreign key.

## Panel access

A user of your application can't open the panel until you let them in. You decide who may, usually with a policy method. This one lets in the admins and the staff:

```rs title="src/policies/admin.rs"
use laravel::auth::policy;

use crate::models::{Role, User};

/// Who may enter the panel, beside what each resource's policy lets them do there.
pub struct AdminPolicy;

#[policy]
impl AdminPolicy {
    pub fn view_panel(user: &User) -> bool {
        matches!(user.role, Role::Admin | Role::Staff)
    }
}
```

Pass the rule to `Panel::new` when you create the panel:

```rs title="src/admin/mod.rs"
use halogen::Panel;
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).renderer::<React>()
}
```

Halogen checks the rule at login and on every request to a protected page. If you take a colleague off the team, they lose the panel on their next click, even with the page open.

If your rule refuses someone at login, they read the same message as for a wrong password. This way the form never tells a stranger which accounts exist. While `APP_DEBUG` is on, the message says that your rule refused them. In production, you may read [the real reason](../reference/events.md#reading-why-a-login-failed) in your log.

### Explaining a refusal

Someone may already be logged in through another part of your application. If your rule refuses them, the panel answers with a `403` page. You may tell them why using `Access::deny`:

```rs title="src/policies/admin.rs"
use laravel::auth::{Access, policy};

use crate::models::User;

pub struct AdminPolicy;

#[policy]
impl AdminPolicy {
    pub fn view_panel(user: &User) -> Access {
        if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only an admin may use this panel.")
        }
    }
}
```

### Opening a panel during development

While you build a panel, you may want to let in anyone with an account, but only in the local and testing environments. Check the environment in the rule. This one also asks for a verified email address:

```rs title="src/policies/admin.rs"
use laravel::auth::policy;
use laravel::config::app::Environment;

use crate::models::User;

pub struct AdminPolicy;

#[policy]
impl AdminPolicy {
    pub fn view_panel(user: &User) -> bool {
        matches!(
            laravel::config().app.env,
            Environment::Local | Environment::Testing
        ) && user.email_verified_at.is_some()
    }
}
```

If you don't have a rule yet, you may pass `any_user`, which lets in every user who logs in:

```rs title="src/admin/mod.rs"
use halogen::{Panel, any_user};
use halogen_react::React;

use crate::models::User;

pub fn panel() -> Panel<User> {
    Panel::new(any_user::<User>).renderer::<React>()
}
```

:::warning
`any_user` lets in everyone, in production too. The `halogen:doctor` command reports it outside local and testing. Replace it with a rule before you deploy.
:::

### Testing the rule

Test this rule, as it guards the whole panel. Request a page as a member of the staff, then as a guest:

```rs title="tests/access.rs"
use app::admin::resources::OrderResource;
use app::models::User;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_whole_team_opens_the_panel(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;

    app.halogen()
        .index::<OrderResource>()
        .acting_as(&staff)
        .await
        .assert_ok();
    app.halogen()
        .index::<OrderResource>()
        .await
        .assert_redirect_to("/admin/login");
    Ok(())
}
```

## Deciding what each user may do

Once a user is in, your policies decide what they may do. In a store, for example, the staff may ship an order while only an admin may change a product.

- [Authorization](authorization.md) shows how to limit the records, the fields and the actions that a user reaches.
- [Policies](policies.md) lists the method behind each operation, such as creating or deleting a record.

## Accounts

You turn on each account page with a method of the panel. Add the ones that your team needs:

- [Login](login.md): change the form and its limits, or use your application's own login page.
- [Registration](registration.md): let colleagues create their own account and verify their email address.
- [Password Reset](password-reset.md): email a link to someone who forgot their password.
- [Inviting Colleagues](inviting-colleagues.md): create an account for someone and email them an invitation.
- [Profile](profile.md): let users edit their details, change their password and delete their account.
- [Social Login](social-login.md): add buttons for GitHub, Google and other providers.
- [Company Login](company-login.md): use the accounts and the groups of your company.
- [Multi-Factor Authentication](multi-factor-authentication.md): ask for a code or a passkey as a second step.
- [Impersonation](impersonation.md): let an admin see the panel as a colleague does.

## Several stores in one panel

If your users work for more than one store, [tenancy](tenancy.md) keeps the records of each store apart. You may then let users open a store themselves, give each store its own domain and [charge for it](tenant-domains-and-billing.md).

## Available methods

| Option | Method | Does |
|---|---|---|
| Access rule | `Panel::new` | Decide who may open the panel. |
| Refusal | `Access::deny` | Refuse a user with a reason. |
| Everyone | `any_user` | Let in every user who logs in. |
