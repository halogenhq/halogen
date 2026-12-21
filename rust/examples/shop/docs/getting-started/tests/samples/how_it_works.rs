//! The samples of docs/getting-started/how-it-works.md.

mod hooks_write_events_2 {
    //#region getting-started/how-it-works/writes-2
    use halogen::events::RecordUpdated;
    use laravel::event::{Event, listener};

    use crate::models::{OrderItem, Product};

    /// Puts a cancelled order's items back on the shelf, with the save that cancels it.
    #[listener(at_dispatch)]
    pub async fn restock_cancelled_order(
        event: Event<RecordUpdated>,
    ) -> laravel::Result<()> {
        let cancelled = event
            .change("status")
            .is_some_and(|status| status.new == "cancelled");
        let Some(order_id) = event
            .key
            .as_i64()
            .filter(|_| event.resource == "orders" && cancelled)
        else {
            return Ok(());
        };
        let items = OrderItem::query()
            .filter(OrderItem::order_id.eq(order_id))
            .get()
            .await?;
        for item in items {
            if let Some(mut product) = Product::find(item.product_id).await? {
                product.increment(Product::stock, item.quantity).await?;
            }
        }
        Ok(())
    }
    //#endregion getting-started/how-it-works/writes-2
}
