//! The samples of docs/rust/users-and-access/password-confirmation.md.

pub mod protect_action {
    //#region users-and-access/password-confirmation/1
    use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
    use laravel::auth::Access;

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, OrderStatus, User};

    /// Marks an open order as cancelled.
    #[derive(Action)]
    pub struct CancelOrder;

    impl Action<OrderResource> for CancelOrder {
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
            Ok(match user.is_admin() && order.status.is_open() {
                true => Access::allow(),
                false => Access::deny("Only an admin cancels an open order."),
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
    //#endregion users-and-access/password-confirmation/1
}

pub mod choose_timeout {
    //#region users-and-access/password-confirmation/2
    use halogen::Panel;
    use halogen_react::React;
    use laravel::time::ToSpan;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .password_confirmation(15.minutes())
    }
    //#endregion users-and-access/password-confirmation/2
}
