//! The samples of docs/tables/grouping.md.

pub mod add_summary_column {
    //#region tables/grouping/summaries-1
    use halogen::table::{Average, Sum, Table, TextColumn};

    use crate::models::{OrderItem, Product};

    fn table(table: Table<OrderItem>) -> Table<OrderItem> {
        table.columns((
            TextColumn::relationship(OrderItem::product, Product::name).label("Product"),
            TextColumn::new(OrderItem::quantity).summarize((Sum::new(), Average::new())),
        ))
    }
    //#endregion tables/grouping/summaries-1
}

pub mod pick_summaries {
    //#region tables/grouping/summaries-2
    use halogen::table::{Count, Range, Table, TextColumn};

    use crate::models::Order;

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            TextColumn::new(Order::number),
            TextColumn::new(Order::placed_at)
                .date()
                .summarize(Range::new()),
            TextColumn::new(Order::shipped_at)
                .date()
                .summarize(Count::new().label("Shipped")),
        ))
    }
    //#endregion tables/grouping/summaries-2
}

pub mod count_icons {
    //#region tables/grouping/summaries-count-icons
    use halogen::Icon;
    use halogen::table::{Count, IconColumn, Table, TextColumn};

    use crate::models::Order;

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            TextColumn::new(Order::number),
            IconColumn::new(Order::gift_wrap)
                .true_icon(Icon::Gift)
                .labels([(true, "Gift wrapped"), (false, "Plain")])
                .summarize(Count::new().icons()),
        ))
    }
    //#endregion tables/grouping/summaries-count-icons
}

pub mod label_summary_pin_locale {
    //#region tables/grouping/summaries-4
    use halogen::table::{Sum, TextColumn};

    use crate::models::OrderItem;

    fn main() {
        let _ = TextColumn::new(OrderItem::quantity)
            .summarize(Sum::new().label("Units").locale("en-US"));
    }
    //#endregion tables/grouping/summaries-4
}
