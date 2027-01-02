# Profile

Let users edit their own details, change their password or email address, log out other devices, and delete their account.

## Introduction

A profile is the page where users edit their own account. You decide what it shows. Create one with this command:

```shell
cargo run -- make:halogen-page Profile --profile
```

It is a [page with a form](../panels/custom-pages.md). `mount` fills the form for the user who is logged in, and `submit` saves it. This one edits their name:

```rs title="src/admin/pages/profile.rs" preview="A profile form with one Name field holding Olivia Martin."
use halogen::form::{Form, TextInput};
use halogen::{ActionResult, Input};
use serde::{Deserialize, Serialize};

use crate::models::User;
use crate::policies::AdminPolicy;

#[derive(Input, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
}

#[halogen::page(slug = "profile", title = "Profile", policy = AdminPolicy::view_panel)]
impl halogen::Page for ProfilePage {
    fn components(form: Form<Profile>) -> Form<Profile> {
        form.components([TextInput::new(Profile::name).required().max_length(255)])
    }

    async fn mount(user: &User) -> laravel::Result<Option<Profile>> {
        Ok(Some(Profile {
            name: user.name.clone(),
        }))
    }

    async fn submit(user: &User, profile: Profile) -> laravel::Result<ActionResult> {
        user.clone().update().name(profile.name).await?;
        Ok(ActionResult::success("Profile saved."))
    }
}
```

Pass it to the panel's `profile` method:

```rs title="src/admin/mod.rs"
.profile::<pages::ProfilePage>()
```

The page becomes the first link of the user menu, and stays out of the sidebar.

Below your form, Halogen adds the sections that you don't have to write. Every profile has one to change the password, unless the panel is [without a password login](login.md#logging-in-without-a-password). [Second factors](multi-factor-authentication.md) and [account deletion](#delete-the-account) add theirs when you turn them on, and so does the switch of the [discussions' emails](../panels/collaboration.md#mute). A form of plain fields stands under the title "Your details". From three sections on, links at the top of the page lead to each one.

If your users connect scripts or AI clients, you may also add `AiAccess` to the form. It lists their [access tokens](../ai-and-api/access-tokens.md).

## Changing the password

In the "Update password" section, a user types their current password once and the one they want twice. The section has its own button, so it doesn't save the rest of the profile. The button sends a `PUT` request to `/admin/password`.

Changing the password logs the user out of their other devices. Their access tokens and connected apps keep working. Only a [password reset](password-reset.md#access-tokens-and-connected-apps) ends those.

A user may try five times a minute, so nobody can guess the password at an unlocked computer.

## Logging out other devices

A user who lost a phone, or stayed logged in on a colleague's computer, may log it out from their profile. The "Devices" section lists where they are logged in. This device comes first, then the ones they used last. Each has its browser, its system, its IP address and the time it was last active. The section shows up to 50 devices and counts the rest.

The list reads Laravel's `sessions` table, so it needs the `database` session driver:

```ini {title=".env"}
SESSION_DRIVER=database
```

With another driver, the section has its button alone.

A user who comes in through a request guard of your own has no session in that table, so they see no list.

**Log out other devices** asks for the user's password, then ends every session but this one. The tries count toward the five a minute of the password section. Access tokens and connected apps keep working. A user without a password sees the list alone, and so does everyone if the panel is [without a password login](login.md#logging-in-without-a-password).

A few things about the list may surprise a user:

- A page that refreshes itself doesn't count as activity, so a device with an open tab may look idle.
- A device leaves the list when its session ends. If the user checked "Remember me" there, the browser logs them back in on the next visit. The button ends that too.
- Behind a load balancer, every device may have the same address. [Tell Laravel which proxies you trust](../production/deployment.md#trusting-your-proxy-and-hosts).
- A colleague who is [impersonating](impersonation.md) the user is one of the devices. They don't see the section themselves.

If a user finds a device that they don't know, they should change their password, which also logs out the other devices.

Halogen dispatches `OtherDevicesLoggedOut` when a user presses the button. It is in `halogen::events`.

### Hiding the devices

If several people share an account, each of them would see the others' addresses and could log them out. You may leave the section out using `without_devices`:

```rs title="src/admin/mod.rs"
.profile::<pages::ProfilePage>()
.without_devices()
```

## Asking for the current password

You may ask for the password before some fields of your form change, such as the email address. Add a password field and call `current_password` on it. Halogen then compares what the user types with their password:

```rs title="src/admin/pages/profile.rs" preview="A profile form with Name holding Olivia Martin, Email holding admin@example.com and an empty Current password field with the hint Required to change your email"
use halogen::form::{Form, TextInput};
use halogen::json::{Map, Value};
use halogen::{ActionResult, Input};
use laravel::validation::{DatabaseRules, Rule, Rules};
use serde::{Deserialize, Serialize};

use crate::models::User;
use crate::policies::AdminPolicy;

/// What the profile edits of the logged-in member of the team.
#[derive(Input, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub email: String,
    /// The current password, which a new email needs, and which the page never shows.
    #[serde(default, skip_serializing)]
    pub current_password: Option<String>,
}

#[halogen::page(slug = "profile", title = "Profile", policy = AdminPolicy::view_panel)]
impl halogen::Page for ProfilePage {
    fn components(form: Form<Profile>) -> Form<Profile> {
        form.components((
            TextInput::new(Profile::name).required().max_length(255),
            TextInput::new(Profile::email)
                .email()
                .required()
                .max_length(255),
            TextInput::new(Profile::current_password)
                .label("Current password")
                .password()
                .current_password()
                .hint("Required to change your email"),
        ))
    }

    async fn mount(user: &User) -> laravel::Result<Option<Profile>> {
        Ok(Some(Profile {
            name: user.name.clone(),
            email: user.email.clone(),
            current_password: None,
        }))
    }

    async fn submit(user: &User, profile: Profile) -> laravel::Result<ActionResult> {
        if profile.email != user.email {
            halogen::accounts::require_password_confirmation::<User>().await?;
            let input = Map::from_iter([(
                "email".to_owned(),
                Value::from(profile.email.as_str()),
            )]);
            Rules::new()
                .field("email", [Rule::unique(User::email).ignore(user.id)])
                .validate(&input)
                .await?;
            halogen::accounts::request_email_change(user, &profile.email).await?;
        }

        user.clone().update().name(profile.name).await?;
        Ok(ActionResult::success("Profile saved."))
    }
}
```

A user who only edits their name can leave the field empty. When the address changes, `require_password_confirmation` asks for the password. These checks share the five tries a minute with the password section.

Someone without a password doesn't see this field, and neither does anyone if the panel is [without a password login](login.md#logging-in-without-a-password). They [confirm it's them](#what-counts-as-a-confirmation) in another way: Halogen sends them to `/admin/confirm-password`, which leads back to the form.

To check a password in your own code, call `check_current_password`. A wrong password comes back as an error for the `current_password` field, and the order in this example isn't changed. Someone without a password confirms it's them instead:

```rs title="src/orders.rs"
use halogen::accounts::check_current_password;

use crate::models::{Order, OrderStatus, User};

pub async fn cancel_order(
    order: &mut Order,
    user: &User,
    password: &str,
) -> laravel::Result<()> {
    check_current_password(user, password).await?;

    order.update().status(OrderStatus::Cancelled).await
}
```

## Email changes

The sample above doesn't save the address at once. It calls `request_email_change`, and the user keeps their old address until they prove that the other one is theirs. Turn this on using `email_change_verification`:

```rs title="src/admin/mod.rs"
.email_change_verification()
.profile::<ProfilePage>()
```

Halogen sends two emails from the queue, so [run a worker](../production/queues-and-files.md):

- The address that the user asked for gets a link that confirms the change. It works for one hour, and only for the user who asked.
- The old address gets a link that cancels the change, or undoes it. It works for 24 hours, without logging in. If someone else asked for the change, the owner of the account can take the old address back.

A user may ask for two changes a minute. The links may be opened six times a minute for one user, and six times from one network. Once the user has confirmed it's them, check that nobody else has the address, as the sample does. Keep a unique index on the column.

The request needs the password that the user has just typed in the form, as in the sample, or a [recent confirmation](#password-confirmation).

Your user model saves the address. Implement `HasEmailChangeVerification`. Halogen calls `change_email` when either link changes the address. It calls `find_for_email_change` for the link to the old address, which works without a login:

```rs title="src/models/user.rs"
use halogen::accounts::HasEmailChangeVerification;

impl HasEmailChangeVerification for User {
    async fn change_email(&mut self, email: &str) -> laravel::Result<()> {
        self.update()
            .email(email)
            .email_verified_at(laravel::now())
            .await
    }

    async fn find_for_email_change(id: i64) -> laravel::Result<Option<Self>> {
        User::find(id).await
    }
}
```

The model must also [say who is verified](registration.md#preparing-the-user) and have a [mail address](password-reset.md#telling-halogen-where-to-send-the-link).

:::warning
Save the verification time together with the address. If you ever change an address without this flow, empty `email_verified_at` in the same write. Otherwise the user counts as verified for an address that nobody checked.
:::

If the panel uses [email verification](registration.md#email-verification) and you save an unverified address yourself, the user gets a verification link right away.

### Testing an email change

Your test may open both links. This one checks that the address changes only after the link is opened:

```rs title="tests/profile.rs"
use app::admin::pages::{Profile, ProfilePage};
use app::models::User;
use halogen::events::EmailChanged;
use halogen::testing::assert_security_event;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use laravel::{event, mail};

#[laravel::test]
async fn a_new_address_waits_for_its_link(app: Application) -> laravel::Result<()> {
    let (mail, events) = (mail::fake(), event::fake());
    let olivia = User::factory().create().await?;

    let input = FormData::new()
        .set(Profile::name, olivia.name.clone())
        .set(Profile::email, "olivia@shop.test")
        .set(Profile::current_password, Some("password".to_owned()));
    app.halogen()
        .submit::<ProfilePage>(input)
        .acting_as(&olivia)
        .await
        .assert_redirect();
    assert_ne!(
        User::find_or_fail(olivia.id).await?.email,
        "olivia@shop.test"
    );

    let link = mail.email_change_verification_url("olivia@shop.test");
    app.get(link.as_str())
        .acting_as(&olivia)
        .await
        .assert_redirect_to("/admin");
    assert_eq!(
        User::find_or_fail(olivia.id).await?.email,
        "olivia@shop.test"
    );
    assert_security_event::<EmailChanged>(&events, |event| {
        event.actor == json!(olivia.id)
    });
    Ok(())
}
```

Halogen dispatches `EmailChangeRequested`, `EmailChanged` and `EmailChangeReverted`. They are in `halogen::events`.

## Asking for the password before an action

Before something that can't be undone, you may want to be sure who is at the computer. `requires_confirmation` only asks whether to go on. To make the user prove who they are, call `requires_password_confirmation`:

```rs title="src/admin/actions/cancel_order.rs" preview="A Cancel order confirmation for order 10265, saying The order will be marked as cancelled, with Cancel and red Cancel order buttons."
use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
use laravel::auth::Access;

use crate::models::{Order, OrderStatus, User};

/// Marks an open order as cancelled.
#[derive(Action)]
pub struct CancelOrder;

impl Action for CancelOrder {
    type Model = Order;
    type User = User;
    type Input = ();

    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition
            .icon(Icon::CircleX)
            .color(Color::Danger)
            .requires_confirmation()
            .modal_description("The order will be marked as cancelled.")
            .requires_password_confirmation()
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(if user.is_admin() && order.status.is_open() {
            Access::allow()
        } else {
            Access::deny("Only an admin cancels an open order.")
        })
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        order.update().status(OrderStatus::Cancelled).await?;
        Ok(ActionResult::success(format!(
            "Order #{} cancelled.",
            order.number
        )))
    }
}
```

When the user presses **Cancel order**, a dialog asks for their password where they are. A right password closes the dialog and runs the action, with what they typed in its form and the records they selected. A wrong one shows its error in the dialog. If they close the dialog, the action doesn't run and its form stays as it was.

The server checks the confirmation again on every run, after the action's policy. If the confirmation ran out before the action arrived, it sends the user to the page at `/admin/confirm-password`, which leads back to the action. A store with [its own domain](tenant-domains-and-billing.md#domains) always uses this page. Changing a second factor, [connecting an AI client](../ai-and-api/oauth.md) and an action in a [notification](../panels/notifications.md) use this page too. A JSON request gets a `423`.

To protect your own code, call `halogen::accounts::require_password_confirmation::<User>()` and return its error. The user goes to the same page. Outside a panel, the answer is a `423`.

### What counts as a confirmation

Halogen asks each user for the strongest proof they have:

- A user with a [second factor](multi-factor-authentication.md) uses it.
- A user without one enters their password.
- A user with neither, such as one who came through [social login](social-login.md), needs a recent login. So does everyone without a second factor if the panel is [without a password login](login.md#logging-in-without-a-password).

"Remember me" doesn't count as a login here. Neither does [impersonating](impersonation.md) the user.

A user may try five times a minute from one network, and 20 times in ten minutes from all networks together. A right answer clears both counts. Wrong answers also count for the network as a whole. This count is separate from its [failed logins](login.md#limit-failed-logins), but has the same limit.

### Changing how long it lasts

By default, a confirmation lasts three hours in the same session. You may change that using `password_confirmation` on the panel. Here it lasts 15 minutes:

```rs title="src/admin/mod.rs"
.password_confirmation(15.minutes())
```

The shortest time is one second. With less, your application doesn't start.

### Testing a confirmation

Halogen dispatches `PasswordConfirmed` and `PasswordConfirmationFailed` from `halogen::events`. This test confirms a password and looks for the event:

```rs title="tests/accounts.rs"
use app::models::User;
use halogen::events::PasswordConfirmed;
use halogen::testing::assert_security_event;
use laravel::event;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_password_confirms_the_logged_in_user(
    app: Application,
) -> laravel::Result<()> {
    let events = event::fake();
    let olivia = User::factory().create().await?;

    app.post("/admin/confirm-password")
        .acting_as(&olivia)
        .json(json!({ "password": "password" }))
        .await
        .assert_status(201);

    assert_security_event::<PasswordConfirmed>(&events, |event| {
        event.actor == json!(olivia.id)
    });
    Ok(())
}
```

## Deleting the account

You may let users delete their own account from their profile using `account_deletion`:

```rs title="src/admin/mod.rs"
.profile::<pages::ProfilePage>()
.account_deletion()
```

The profile then has a "Delete account" section. Before it deletes anything, Halogen asks "Delete your account?" and for a [confirmation of who they are](#what-counts-as-a-confirmation). Afterwards the user is logged out and returns to the login page.

The panel needs a profile for this. Without one, your application doesn't start.

Your user model does the deleting. Implement `HasAccountDeletion`:

```rs title="src/models/user.rs"
/// A member of the team who leaves deletes their account from the profile. The orders that
/// they took by phone stay, and the taker's foreign key empties with the user's row.
impl HasAccountDeletion for User {
    async fn delete_account(self) -> laravel::Result<()> {
        self.delete().await
    }
}
```

:::warning
Deleting a user also deletes every record whose foreign key cascades. Check your own tables before you turn this on.
:::

Halogen [erases the user from its own tables](../production/personal-data.md#removing-a-user): it deletes what is theirs, such as their notifications and access tokens, empties their messages in the discussions, and takes their ID out of the activity log.

If a foreign key refuses the deletion, the account stays and the user reads that it is still in use.

### Choosing who may delete their account

Use `account_deletion_for` instead to let a policy decide. In this store the staff may leave, but an admin has to ask another admin:

```rs title="src/admin/mod.rs"
use halogen::{Panel, ability};
use halogen_react::React;
use laravel::auth::{Access, policy};

use crate::models::User;
use crate::policies::AdminPolicy;

pub struct AccountPolicy;

#[policy]
impl AccountPolicy {
    /// The staff leave on their own, and an admin's account closes once another admin
    /// takes the catalog over.
    pub fn delete_own_account(user: &User) -> Access {
        if user.is_admin() {
            Access::deny("Ask another admin to close your account.")
        } else {
            Access::allow()
        }
    }
}

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .profile::<pages::ProfilePage>()
        .account_deletion_for(ability!(AccountPolicy::delete_own_account))
}
```

A user who may not delete their account sees your reason in place of the button. If they send the request anyway, they get a `403`. So does anyone who is impersonating another user.

### Cleaning up first

You may want to keep what the user worked on. Do it in `delete_account`, before you delete the user. This one hands the user's orders to another admin:

```rs title="src/models/user.rs"
use halogen::accounts::HasAccountDeletion;

use crate::models::{Order, Role};

impl HasAccountDeletion for User {
    async fn delete_account(self) -> laravel::Result<()> {
        let admin = User::query()
            .filter(User::role.eq(Role::Admin))
            .filter(User::id.ne(self.id))
            .first_or_fail()
            .await?;
        Order::query()
            .filter(Order::user_id.eq(self.id))
            .update()
            .user_id(Some(admin.id))
            .await?;

        self.delete().await
    }
}
```

Everything runs in one database transaction. If your code returns an error, the account stays and so do the orders. That also happens here when there is no other admin.

Halogen dispatches `halogen::events::AccountDeleted` in the same transaction, before it erases the user from its own tables. `delete_account` runs after that, so use a [listener](../reference/events.md) of the event to hand over what these tables hold, such as the user's saved views.

## Available methods

These are the methods of the panel:

| Option | Method | Does |
|---|---|---|
| Profile page | `profile` | Choose the page where users edit their account. |
| Email change | `email_change_verification` | Keep the old address until the other one is confirmed. |
| Confirmation time | `password_confirmation` | Set how long a confirmation lasts. |
| Devices | `without_devices` | Leave out the devices that the user is logged in on. |
| Account deletion | `account_deletion`, `account_deletion_for` | Let users delete their account, or let a policy decide. |
| Cleanup | `HasAccountDeletion::delete_account` | Run your code before the user is deleted. |

You use these on the form, on an action, on your user model or in your own code:

| Option | Method | Does |
|---|---|---|
| Password field | `current_password` | Compare a field with the user's password. |
| Password check | `halogen::accounts::check_current_password` | Check a password in your own code. |
| Address request | `halogen::accounts::request_email_change` | Send the two links. |
| Address change | `change_email`, `find_for_email_change` | Save the confirmed address. |
| Action | `requires_password_confirmation` | Ask for the password before an action. |
| Own code | `halogen::accounts::require_password_confirmation` | Ask for the password in a page or a handler. |
| Access tokens | `AiAccess` | List the user's tokens and AI clients. |
