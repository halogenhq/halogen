//! The samples of docs/rust/actions/undo.md.

pub mod make_run_undoable {
    //#region actions/undo/1
    use halogen::{Action, ActionDefinition, BulkAction, Icon, RowPatch};
    use laravel::auth::Access;

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    #[derive(Action)]
    pub struct MarkSelectedAsShipped;

    impl BulkAction<OrderResource> for MarkSelectedAsShipped {
        type Input = ();

        fn definition(definition: ActionDefinition<Order>) -> ActionDefinition<Order> {
            definition
                .label("Mark as shipped")
                .icon(Icon::Truck)
                .deselect_records_after_completion()
                .optimistic(RowPatch::new().set(Order::status, OrderStatus::Shipped))
                .undoable()
        }

        async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
            Ok(OrderPolicy::ship(user, order))
        }

        async fn handle(
            order: &mut Order,
            _user: &User,
            _input: &(),
        ) -> laravel::Result<()> {
            order
                .update()
                .status(OrderStatus::Shipped)
                .shipped_at(laravel::now())
                .await
        }
    }
    //#endregion actions/undo/1
}

pub mod undo_another_action {
    //#region actions/undo/2
    use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
    use laravel::auth::Access;

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, OrderItem, OrderPolicy, OrderStatus, Product, User};

    /// Calls off an open order and puts its items back on the shelf.
    #[derive(Action)]
    pub struct CancelOrder;

    /// Opens a cancelled order again and takes its items off the shelf.
    #[derive(Action)]
    pub struct ReopenOrder;

    impl Action<OrderResource> for CancelOrder {
        type Input = ();

        fn definition(
            definition: ActionDefinition<Order, ()>,
        ) -> ActionDefinition<Order, ()> {
            definition
                .icon(Icon::CircleX)
                .color(Color::Danger)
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
            restock(order, 1).await?;
            order.update().status(OrderStatus::Cancelled).await?;
            Ok(ActionResult::success("Order cancelled.").undo::<ReopenOrder>())
        }
    }

    impl Action<OrderResource> for ReopenOrder {
        type Input = ();

        fn definition(
            definition: ActionDefinition<Order, ()>,
        ) -> ActionDefinition<Order, ()> {
            definition
                .label("Reopen")
                .icon(Icon::RotateCcw)
                .visible_with(|order: &Order| order.status == OrderStatus::Cancelled)
        }

        async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
            Ok(OrderPolicy::update(user, order).into())
        }

        async fn handle(
            order: &mut Order,
            _user: &User,
            _input: (),
        ) -> laravel::Result<ActionResult> {
            restock(order, -1).await?;
            order.update().status(OrderStatus::Pending).await?;
            Ok(ActionResult::success("Order reopened."))
        }
    }

    /// Puts each item of `order` back in stock, or with `-1` takes it out.
    async fn restock(order: &Order, sign: i32) -> laravel::Result<()> {
        let items = OrderItem::query()
            .filter(OrderItem::order_id.eq(order.id))
            .get()
            .await?;
        for item in items {
            let found = Product::query()
                .filter(Product::id.eq(item.product_id))
                .first()
                .await?;
            if let Some(mut product) = found {
                let stock = product.stock + sign * item.quantity;
                product.update().stock(stock).await?;
            }
        }
        Ok(())
    }
    //#endregion actions/undo/2
}
