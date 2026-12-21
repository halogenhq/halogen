//! The samples of docs/panels/realtime.md.

mod follow_own_event_2 {
    //#region panels/realtime/live-data-3
    use halogen::table::{Table, TextColumn};

    use crate::events::OrderPlaced;
    use crate::models::Order;

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((
                TextColumn::new(Order::number),
                TextColumn::new(Order::status).badge(),
            ))
            // Orders arrive from the storefront while the team works the list.
            .live_on_channel::<OrderPlaced>("storefront.orders")
    }
    //#endregion panels/realtime/live-data-3
}
