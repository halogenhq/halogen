---
title: Customize the user menu
description: Add links and actions to the user menu, change the name and avatar it shows, and move it to the sidebar or leave it out.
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

Give users links and actions they can reach from any panel page through their avatar menu.

Before you start: configure a panel as described in [Panels](index.md).

## Add links and actions

Pass links and typed actions to `Panel::user_menu_items`:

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

Each call adds a group above the theme choices, separated from other groups by a divider. The example links to the storefront and help center and lets admins cancel unpaid orders.

A link uses `MenuItem::new(label).url(..)`. It accepts `icon`, `color`, `open_url_in_new_tab()` and `visible(policy)`. The visibility policy takes no record. A missing URL fails boot with "a user menu item has no URL: give it one, as in `MenuItem::new(\"Billing\").url(\"/billing\")`".

`MenuItem::action::<A>()` takes a `UserMenuAction<User>`. Its definition controls its label, appearance and modal; `authorize` controls visibility and execution. It posts to `/admin/user-menu/actions/{name}` and displays its result as a toast. A denied request returns `403` with the denial message. Duplicate action names fail boot with "the user menu has the action `cancel-unpaid-orders` twice".

[Write an action](../actions/write-an-action.md) covers definitions and results. User menu actions have no record context. Relationship selects, uploads and `unique` fields in their modals panic during panel construction.

In a panel with [tenants](../tenancy/index.md), actions run under the current tenant. Literal URLs remain literal: `/admin/settings` doesn't acquire a tenant segment. Outside a tenant, the menu omits the profile link.

## Change the name and the avatar

Set `user_name_with` and `user_avatar_with` to resolve the display values:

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

`user_name_with` takes `Fn(&User) -> String`; the example displays "Olivia Martin (Admin)". Without it, the menu reads `name`, falling back to the login. `user_avatar_with` takes `Fn(&User) -> Option<String>` and otherwise reads `avatar_url`. Missing images use initials.

The default [Content Security Policy](../deployment/csp.md) loads images from the panel's origin. Serve avatars there or add the image origin to `img-src`.

## Move or remove the menu

The menu opens from the avatar at the top bar's end. It includes the user's name, the [profile page](../users-and-access/profile.md) when configured, theme choices and **Log out**.

`user_menu_position(UserMenuPosition::Sidebar)` moves it to the sidebar's foot with a visible name. A panel with `without_topbar()` also places it there. With [top navigation or no navigation](navigation.md#move-the-navigation-to-the-top-bar), it stays in the top bar.

`without_user_menu()` removes the menu and all its controls. Provide another logout path for your application; theme selection follows the [panel's default](branding.md#choose-light-or-dark).

## What logging out forgets

Logout ends the session and clears panel browser storage under `halogen:`. This includes remembered list queries, dashboard filters, column layouts, collapsed groups and recent records. Database-backed [saved views](../tables/saved-views.md) remain associated with the account.

The [single-key shortcut preference](command-palette.md#turn-single-key-shortcuts-off) survives logout because it belongs to the person using the keyboard.

## See also

- How-to: [Organize the navigation](navigation.md)
- How-to: [Brand a panel](branding.md)
- Reference: [`MenuItem` on docs.rs](https://docs.rs/halogen/latest/halogen/struct.MenuItem.html)
