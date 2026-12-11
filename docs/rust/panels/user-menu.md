---
title: "Customize the user menu"
description: Add account-wide links and authorized actions to the user menu, offer the panel's languages, and choose its name, avatar and placement.
type: how-to
related:
  - users-and-access/profile
  - panels/languages
  - panels/navigation
  - actions/placing-actions
  - panels/branding
prerequisites:
  - panels
filament: User menu
---

The user menu holds what belongs to the person rather than to a page: links to the storefront, commands that act on the whole store, the theme, the panel's languages and the logout. Configure a [panel](index.md) before you add to it.

The menu lists, from top to bottom, your groups of links and actions, the theme choice, the panel's languages when it offers more than one, and **Log out**.

## Add links and actions

Each `user_menu_items` call adds one group above the theme choice:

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

A link takes a URL, an optional icon and color, whether it opens in a new tab, and an ability that shows it. A link without a URL fails the boot. `MenuItem::action::<A>()` takes a `UserMenuAction<User>`, whose definition sets its trigger and its modal.

The action's `authorize` runs to show the item and again when the action runs. A denial answers `403`, and the handler doesn't run. An action posts to `{panel}/user-menu/actions/{name}`, and two actions of the same ID fail the boot. The contract's naming rule gives `CancelUnpaidOrders` the ID `cancel-unpaid-orders`.

A user menu action has no record. Relationship fields, uploads and uniqueness rules that depend on a resource have no table to read in its modal. In a panel with tenants, scope your models' queries to the identified tenant yourself: the menu doesn't scope `Order::query()`.

## Offer the panel's languages

A panel that lists more than one locale with [`Panel::locales`](languages.md#offer-a-choice-of-languages) shows a **Language** group, each language named in its own words, such as **English** and **Español**, with the page's language marked. Each item carries its language's `lang` attribute, so a screen reader reads its name in that language.

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .translations("es", r#"{ "resources.created": "Creado." }"#)
        .locales(["en", "es"])
}
# fn main() {}
```

Choosing a language visits `PUT {panel}/locale`, which keeps the page, its scroll position and a form's unsaved input, and draws the page again in that language. The browser keeps the choice, and [`on_locale_changed`](languages.md#offer-a-choice-of-languages) saves a user's with their settings. A panel with one locale shows no group.

## Choose the displayed identity

Resolve the name and the avatar's URL from the user:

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

The name's closure returns a `String`, and the avatar's an `Option<String>`. Without them, the menu reads the user's `name` and `avatar_url`, and falls back to their login and their initials. An avatar's image must pass the panel's CSP: [Content Security Policy](../deployment/csp.md) explains the origins it allows.

## Place the account controls

The menu opens from the avatar at the end of the top bar. `user_menu_position(UserMenuPosition::Sidebar)` moves it to the sidebar's foot. A panel without a top bar places it there too, and top navigation keeps it in the bar.

`without_user_menu()` removes the menu with its logout, theme and language choices, so your application supplies a logout of its own. The profile's item shows when the panel registers a profile and the page's context allows it.

## Retain the right browser state

Logout ends the session and clears the panel's browser storage under `halogen:`, such as recent records and remembered table layouts. Saved views stay in the database with the account. The single-key shortcuts preference survives, since it belongs to the person at the keyboard, and so does the language the browser keeps.

## See also

- How-to: [Translate a panel](languages.md)
- How-to: [Provide a profile and account page](../users-and-access/profile.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test account flows](../testing/accounts.md)
