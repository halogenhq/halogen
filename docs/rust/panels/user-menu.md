---
title: "Customize the user menu"
description: Add account-wide links and authorized actions to the user menu, then choose its name, avatar and placement.
type: how-to
related:
  - users-and-access/profile
  - panels/navigation
  - actions/placing-actions
  - panels/branding
prerequisites:
  - panels
filament: User menu
---

Give staff storefront links and account-wide commands beside their profile and logout controls. Configure a [panel](index.md) before adding menu items.

## Add links and actions

Each `user_menu_items` call adds one group above the theme controls:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::action::UserMenuAction;
use halogen::{Action, ActionDefinition, ActionResult, Color, Icon, MenuItem, Panel};
use laravel::auth::Access;
use laravel::time::ToSpan;

use crate::models::{Order, OrderStatus, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .user_menu_items([
            MenuItem::new("Storefront")
                .url("https://shop.example.com")
                .open_url_in_new_tab()
                .icon(Icon::Store),
            MenuItem::new("Help center")
                .url("https://help.shop.example.com")
                .open_url_in_new_tab()
                .icon(Icon::LifeBuoy),
        ])
        .user_menu_items([MenuItem::action::<CancelUnpaidOrders>()])
}

/// Cancels the orders still waiting for their payment a week after they were placed.
#[derive(Action)]
pub struct CancelUnpaidOrders;

impl UserMenuAction<User> for CancelUnpaidOrders {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Cancel unpaid orders")
            .icon(Icon::CircleX)
            .color(Color::Danger)
            .requires_confirmation()
            .modal_description("Orders pending for more than 7 days are cancelled.")
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(match user.is_admin() {
            true => Access::allow(),
            false => Access::deny("Only an admin cancels orders."),
        })
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let unpaid = Order::query()
            .filter(Order::status.eq(OrderStatus::Pending))
            .filter(Order::placed_at.lt(laravel::now() - 7.days()))
            .get()
            .await?;
        let count = unpaid.len();
        for mut order in unpaid {
            order.update().status(OrderStatus::Cancelled).await?;
        }
        Ok(ActionResult::success(format!("Cancelled {count} unpaid orders.")))
    }
}
# fn main() {}
```

Links take a URL, optional icon and color, tab behavior and a visibility ability. Missing URLs fail boot. `MenuItem::action::<A>()` takes a `UserMenuAction<User>` whose definition controls its trigger and modal.

The action's `authorize` runs for visibility and again on execution. A denial answers `403`; the handler doesn't run. Actions post to `{panel}/user-menu/actions/{name}`. Duplicate action IDs fail boot. The contract's naming rule gives `CancelUnpaidOrders` the ID `cancel-unpaid-orders`.

User-menu actions have no record. Relationship fields, uploads and resource-dependent uniqueness rules cannot resolve a resource table in their modals. In a tenant panel, scope application model queries explicitly to the identified tenant; menu placement doesn't scope `Order::query()`.

## Choose the displayed identity

Resolve names and avatar URLs from the user:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{HasLabel, Panel};

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .user_name_with(|user: &User| format!("{} ({})", user.name, user.role.label()))
        .user_avatar_with(|user: &User| Some(format!("/avatars/{}.png", user.id)))
}
# fn main() {}
```

The name callback returns a `String`; the avatar callback returns `Option<String>`. Defaults read `name` and `avatar_url`, with login and initials as fallbacks. Images must satisfy the panel's CSP; [deployment CSP](../deployment/csp.md) explains allowed origins.

## Place the account controls

The default menu opens from the top bar's avatar. `user_menu_position(UserMenuPosition::Sidebar)` moves it to the sidebar foot. Removing the top bar also places it there; top navigation keeps it in the bar.

`without_user_menu()` removes the menu and its logout and theme controls. Supply a logout control in your application when using that option. The profile item appears when a profile is registered and the current context permits it.

## Retain the right browser state

Logout ends the session and clears panel browser storage under `halogen:`, including recent records and remembered table layouts. Database saved views remain associated with the account. The single-key shortcut preference survives because it belongs to the person using the keyboard.


## See also

- How-to: [Provide a profile and account page](../users-and-access/profile.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test account flows](../testing/accounts.md)
