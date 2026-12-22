//#region panels/realtime/live-data-2
use laravel::event::Event;

/// A customer placed an order at the storefront's checkout.
#[derive(Event)]
#[event(broadcast(private = "storefront.orders"))]
pub struct OrderPlaced {
    pub order_id: i64,
}
//#endregion panels/realtime/live-data-2
