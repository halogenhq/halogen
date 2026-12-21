//! The samples of docs/actions/index.md.

pub mod write_does {
    //#region actions/index/write-an-action-2
    use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
    use laravel::auth::Access;

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    /// Calls off an order that hasn't left the warehouse.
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
                .visible_with(|order: &Order| order.status.is_open())
        }

        async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
            Ok(OrderPolicy::update(user, order).into())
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
    //#endregion actions/index/write-an-action-2
}

pub mod list_resource {
    use crate::models::{Order, User};
    use halogen::{Action, ActionDefinition, ActionResult};
    use laravel::auth::Access;
    #[derive(Action)]
    pub struct CancelOrder;
    impl Action<OrderResource> for CancelOrder {
        type Input = ();
        fn definition(
            definition: ActionDefinition<Order, ()>,
        ) -> ActionDefinition<Order, ()> {
            definition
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
    //#region actions/index/write-an-action-3
    use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction};

    use crate::admin::actions::MarkAsShipped;
    use crate::admin::resources::OrderResource;

    fn record_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
        actions.add::<MarkAsShipped>().group(
            ActionGroup::new()
                .add::<CancelOrder>() // [!code ++]
                .add::<EditAction>()
                .add::<DeleteAction>(),
        )
    }
    //#endregion actions/index/write-an-action-3
}

pub mod serve_several_resources_one {
    //#region actions/index/write-an-action-4
    use halogen::{Action, ActionDefinition, ActionResult, ModelResource};
    use laravel::auth::Access;

    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    #[derive(Action)]
    pub struct CancelOrder;

    impl<R: ModelResource<Model = Order, User = User>> Action<R> for CancelOrder {
        type Input = ();

        fn definition(
            definition: ActionDefinition<Order, ()>,
        ) -> ActionDefinition<Order, ()> {
            definition.visible_with(|order: &Order| order.status.is_open())
        }

        async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
            Ok(OrderPolicy::update(user, order).into())
        }

        async fn handle(
            order: &mut Order,
            _user: &User,
            _input: (),
        ) -> laravel::Result<ActionResult> {
            order.update().status(OrderStatus::Cancelled).await?;
            Ok(ActionResult::success("Order cancelled."))
        }
    }
    //#endregion actions/index/write-an-action-4
}
