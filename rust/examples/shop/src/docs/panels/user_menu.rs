//! The samples of docs/rust/panels/user-menu.md.

pub mod add_links_actions {
    //#region panels/user-menu/1
    use halogen::action::UserMenuAction;
    use halogen::{Action, ActionDefinition, ActionResult, Color, Icon, MenuItem, Panel};
    use halogen_react::React;
    use laravel::auth::Access;
    use laravel::time::ToSpan;

    use crate::models::{Order, OrderStatus, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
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
            Ok(ActionResult::success(format!(
                "Cancelled {count} unpaid orders."
            )))
        }
    }
    //#endregion panels/user-menu/1
}

pub mod offer_panels_languages {
    //#region panels/user-menu/2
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
    //#endregion panels/user-menu/2
}

pub mod choose_displayed_identity {
    //#region panels/user-menu/3
    use halogen::{HasLabel, Panel};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .user_name_with(|user: &User| {
                format!("{} ({})", user.name, user.role.label())
            })
            .user_avatar_with(|user: &User| Some(format!("/avatars/{}.png", user.id)))
    }
    //#endregion panels/user-menu/3
}
