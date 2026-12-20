use halogen::{
    Action, ActionDefinition, ActionResult, BulkAction, Icon, ResourceHooks, RowPatch,
};
use laravel::auth::Access;

use crate::models::{Order, OrderPolicy, OrderStatus, User};

/// Hands a pending or processing order to the carrier. The row shows it shipped at once,
/// while the server writes it.
#[derive(Action)]
pub struct MarkAsShipped;

impl<R: ResourceHooks<Model = Order, User = User>> Action<R> for MarkAsShipped {
    type Input = ();

    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition
            .icon(Icon::Truck)
            .optimistic(RowPatch::new().set(Order::status, OrderStatus::Shipped))
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(OrderPolicy::ship(user, order))
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        ship(order).await?;
        Ok(ActionResult::success(format!(
            "Order #{} shipped.",
            order.number
        )))
    }
}

/// Hands every selected order that is still open to the carrier, and skips the others.
/// The selected rows show the orders shipped at once, while the server writes them.
#[derive(Action)]
pub struct MarkSelectedAsShipped;

impl<R: ResourceHooks<Model = Order, User = User>> BulkAction<R>
    for MarkSelectedAsShipped
{
    type Input = ();

    fn definition(definition: ActionDefinition<Order>) -> ActionDefinition<Order> {
        definition
            .label("Mark as shipped")
            .icon(Icon::Truck)
            .deselect_records_after_completion()
            .optimistic(RowPatch::new().set(Order::status, OrderStatus::Shipped))
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(OrderPolicy::ship(user, order))
    }

    async fn handle(order: &mut Order, _user: &User, _input: &()) -> laravel::Result<()> {
        ship(order).await
    }
}

async fn ship(order: &mut Order) -> laravel::Result<()> {
    order
        .update()
        .status(OrderStatus::Shipped)
        .shipped_at(laravel::now())
        .await
}
