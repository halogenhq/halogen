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

Put the links and actions each user reaches from anywhere in the panel into the menu under their avatar, and choose what that menu shows.

Before you start: the menu belongs to a panel, which [Panels](index.md) describes.

The user menu opens from the user's avatar at the end of the bar above the page. It shows the user's name, the choice of theme (light, dark or the system's), and **Log out**. A [profile page](../users-and-access/profile.md), when the panel has one, heads the menu under its navigation label.

## Add links and actions

`user_menu_items` adds a group of items above the theme choice, one group for each call, with a divider between groups. Shop's team opens the storefront and the help center from the menu, and an admin cancels the orders that were never paid:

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

An item is one of two kinds:

- **A link**, `MenuItem::new(label).url(..)`, with an `icon`, a `color`, `open_url_in_new_tab()`, and `visible(..)`, which takes a policy method without a record and shows the item only to the users it allows.
- **An action**, `MenuItem::action::<A>()`, of a type that implements `UserMenuAction` for the panel's user. Its definition gives its label, icon, color, confirmation or modal, and its `authorize` decides who sees it. It runs for the user at `POST /admin/user-menu/actions/cancel-unpaid-orders`, after its confirmation or modal if it has one, and its result shows as a toast. A request that runs it for a user its `authorize` denies gets a `403` with the denial's message.

[Write an action](../actions/write-an-action.md) covers definitions, modals and results, which a user menu action shares with every other action. A user menu action runs on no record, so its modal can't hold a relationship select, an upload or a `unique` field, and it panics as the panel is built when it does.

The panel fails to boot when a link has no URL, with "a user menu item has no URL: give it one, as in `MenuItem::new(\"Billing\").url(\"/billing\")`", and when two actions share a name, with "the user menu has the action `cancel-unpaid-orders` twice".

A link to one of the panel's own pages, such as `url("/admin/settings")`, leads to that path whatever the request's tenant. In a panel with [tenants](tenancy.md), the menu and its actions work under the current tenant, and on a page outside any tenant the menu leaves the profile out.

## Change the name and the avatar

The menu shows the user's `name` attribute, or else their login, and their `avatar_url` attribute as the avatar, or else their initials. `user_name` and `user_avatar` show something else:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{HasLabel, Panel};

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .user_name(|user: &User| format!("{} ({})", user.name, user.role.label()))
        .user_avatar(|user: &User| Some(format!("/avatars/{}.png", user.id)))
}
# fn main() {}
```

`user_name` takes `Fn(&User) -> String`, and Shop's menu reads "Olivia Martin (Admin)". `user_avatar` takes `Fn(&User) -> Option<String>`, the URL of an image, and `None` keeps the initials. The panel's [Content Security Policy](../production/csp.md) loads images from the panel's own origin, so serve avatars there, or add their host to the policy's `img-src`.

## Move or remove the menu

`user_menu_position(UserMenuPosition::Sidebar)` moves the menu to the foot of the sidebar, with the user's name beside the avatar. A panel `without_topbar()` keeps it there too, since it has no bar above the page. When the navigation is [in the top bar or left out](navigation.md#move-the-navigation-to-the-top-bar), the menu stays in the bar whatever its position.

`without_user_menu()` removes the menu, its items, the theme choice and the logout with it. Use it for a panel whose users log out from a page of the application, and leave the theme to the [panel's default](branding.md#choose-light-or-dark).

## What logging out forgets

**Log out** ends the session and clears what the browser keeps for the panel under `halogen:` in its storage: the lists' last queries, the dashboards' remembered filters, the tables' column layouts, the folded sidebar groups and the command palette's recent records. The next person at that browser sees none of it. The views that a user saves of the lists live in your database, and wait for their next login (see [Save and share views](../tables/saved-views.md)). The switch for single-key shortcuts keeps its setting, since it belongs to whoever sits at the keyboard rather than to an account (see [Command palette and keyboard shortcuts](command-palette.md#turn-single-key-shortcuts-off)).

## See also

- How-to: [Profile and account page](../users-and-access/profile.md)
- How-to: [Write an action](../actions/write-an-action.md)
- How-to: [Organize the navigation](navigation.md)
- [`MenuItem` on docs.rs](https://docs.rs/halogen/latest/halogen/struct.MenuItem.html)
