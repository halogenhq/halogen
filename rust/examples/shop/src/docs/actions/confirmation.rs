//! The samples of docs/rust/actions/confirmation.md.

pub mod ask_user_confirm {
    //#region actions/confirmation/1
    use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
    use laravel::auth::Access;

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, User};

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
                .modal_description(
                    "The customer gets no parcel, and the order leaves the open tabs.",
                )
                .modal_submit_action_label("Cancel the order")
        }
        async fn authorize(_user: &User, _order: &Order) -> laravel::Result<Access> {
            Ok(Access::allow())
        }
        async fn handle(
            _order: &mut Order,
            _user: &User,
            _input: (),
        ) -> laravel::Result<ActionResult> {
            Ok(ActionResult::none())
        }
    }
    //#endregion actions/confirmation/1
}

pub mod show_record_user_confirms {
    //#region actions/confirmation/2
    use halogen::entries::{Infolist, TextEntry};
    use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
    use laravel::auth::Access;

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, User};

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
                .modal_heading("Cancel this order?")
                .content(Infolist::new().components((
                    TextEntry::new(Order::total).money("USD"),
                    TextEntry::new(Order::shipping_country),
                    TextEntry::new(Order::notes),
                )))
                .modal_submit_action_label("Cancel the order")
        }
        async fn authorize(_user: &User, _order: &Order) -> laravel::Result<Access> {
            Ok(Access::allow())
        }
        async fn handle(
            _order: &mut Order,
            _user: &User,
            _input: (),
        ) -> laravel::Result<ActionResult> {
            Ok(ActionResult::none())
        }
    }
    //#endregion actions/confirmation/2
}

pub mod show_record_user_confirms_2 {
    //#region actions/confirmation/3
    use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
    use laravel::auth::Access;

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, User};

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
                .modal_heading("Cancel this order?")
                .requires_confirmation()
                .modal_description(
                    "The customer gets no parcel; the order leaves the open tabs.",
                )
                .modal_submit_action_label("Cancel the order")
        }
        async fn authorize(_user: &User, _order: &Order) -> laravel::Result<Access> {
            Ok(Access::allow())
        }
        async fn handle(
            _order: &mut Order,
            _user: &User,
            _input: (),
        ) -> laravel::Result<ActionResult> {
            Ok(ActionResult::none())
        }
    }
    //#endregion actions/confirmation/3
}

pub mod ask_password_first {
    //#region actions/confirmation/4
    use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
    use laravel::auth::Access;

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, OrderStatus, User};

    /// Records a refund of what the customer paid, and closes the order.
    #[derive(Action)]
    pub struct RefundOrder;

    impl Action<OrderResource> for RefundOrder {
        type Input = ();

        fn definition(
            definition: ActionDefinition<Order, ()>,
        ) -> ActionDefinition<Order, ()> {
            definition
                .label("Refund")
                .icon(Icon::Undo2)
                .color(Color::Danger)
                .requires_confirmation()
                .modal_description("The customer gets back what they paid.")
                .requires_password_confirmation()
                .visible_with(|order: &Order| order.status != OrderStatus::Cancelled)
        }

        async fn authorize(user: &User, _order: &Order) -> laravel::Result<Access> {
            Ok(match user.is_admin() {
                true => Access::allow(),
                false => Access::deny("Only an admin refunds an order."),
            })
        }

        async fn handle(
            order: &mut Order,
            _user: &User,
            _input: (),
        ) -> laravel::Result<ActionResult> {
            let note = format!("Refunded ${}.", order.total);
            order
                .update()
                .status(OrderStatus::Cancelled)
                .notes(Some(note))
                .await?;
            Ok(ActionResult::success(format!(
                "Order #{} refunded.",
                order.number
            )))
        }
    }
    //#endregion actions/confirmation/4
}

pub mod show_denied_user_may {
    //#region actions/confirmation/5
    use halogen::{Action, ActionDefinition, ActionResult, Icon};
    use laravel::auth::Access;

    use crate::admin::resources::ProductResource;
    use crate::models::{Product, ProductStatus, User};

    #[derive(halogen::Input, serde::Serialize, serde::Deserialize)]
    pub struct RestockInput {
        pub quantity: i32,
    }
    #[derive(Action)]
    pub struct Restock;
    impl Action<ProductResource> for Restock {
        type Input = RestockInput;
        fn definition(
            definition: ActionDefinition<Product, RestockInput>,
        ) -> ActionDefinition<Product, RestockInput> {
            definition
                .icon(Icon::PackagePlus)
                .authorization_tooltip()
                .disabled_with(|product: &Product| {
                    product.status == ProductStatus::Archived
                })
                .tooltip("An archived product takes no stock.")
        }
        async fn authorize(_user: &User, _product: &Product) -> laravel::Result<Access> {
            Ok(Access::allow())
        }
        async fn handle(
            _product: &mut Product,
            _user: &User,
            _input: RestockInput,
        ) -> laravel::Result<ActionResult> {
            Ok(ActionResult::none())
        }
    }
    //#endregion actions/confirmation/5
}
