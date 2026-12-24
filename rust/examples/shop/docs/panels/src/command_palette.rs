//! The samples of docs/panels/command-palette.md.

pub mod configure_search {
    use std::time::Duration;

    use halogen::{Key, KeyBinding, Panel};
    use halogen_react::React;

    use crate::admin::resources::OrderResource;
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/command-palette/1
            .resource::<OrderResource>()
            .global_search_key_bindings([
                KeyBinding::primary(Key::K),
                KeyBinding::new(Key::Slash),
            ])
            .global_search_debounce(Duration::from_millis(300))
        //#endregion panels/command-palette/1
    }
}

pub mod bind_key {
    //#region panels/command-palette/key-bindings-1
    use halogen::{Action, ActionDefinition, ActionResult, Icon, Key, KeyBinding};
    use laravel::auth::Access;

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    #[derive(Action)]
    pub struct MarkAsShipped;
    impl Action<OrderResource> for MarkAsShipped {
        type Input = ();
        fn definition(
            definition: ActionDefinition<Order, ()>,
        ) -> ActionDefinition<Order, ()> {
            definition
                .icon(Icon::Truck)
                .key_bindings([KeyBinding::new(Key::S)])
        }
        async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
            Ok(OrderPolicy::ship(user, order))
        }
        async fn handle(
            order: &mut Order,
            _user: &User,
            _input: (),
        ) -> laravel::Result<ActionResult> {
            order
                .update()
                .status(OrderStatus::Shipped)
                .shipped_at(laravel::now())
                .await?;
            Ok(ActionResult::success(format!(
                "Order #{} shipped.",
                order.number
            )))
        }
    }
    //#endregion panels/command-palette/key-bindings-1
}

pub mod option_without_search {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/command-palette/without-search
            .without_global_search()
        //#endregion panels/command-palette/without-search
    }
}

pub mod bind_alternatives {
    use halogen::{ActionDefinition, Key, KeyBinding};

    use crate::models::Order;

    pub fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition
            //#region panels/command-palette/key-bindings-modifiers
            .key_bindings([
                KeyBinding::new(Key::S).shift(),
                KeyBinding::primary(Key::Enter).alt(),
            ])
        //#endregion panels/command-palette/key-bindings-modifiers
    }
}
