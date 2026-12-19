//! The samples of docs/rust/tables/summaries.md.

pub mod add_summary_column {
    //#region tables/summaries/1
    use halogen::table::{Average, Sum, Table, TextColumn};

    use crate::models::Order;

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            TextColumn::new(Order::number),
            TextColumn::new(Order::total)
                .money("USD")
                .summarize((Sum::new(), Average::new())),
        ))
    }
    //#endregion tables/summaries/1
}

pub mod pick_summaries {
    //#region tables/summaries/2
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
    //#endregion tables/summaries/2
}

pub mod count_icons {
    //#region tables/summaries/count-icons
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
    //#endregion tables/summaries/count-icons
}

pub mod label_summary_pin_locale {
    //#region tables/summaries/4
    use halogen::table::{Sum, TextColumn};

    use crate::models::Order;

    fn main() {
        let _ = TextColumn::new(Order::total)
            .money("USD")
            .summarize(Sum::new().label("Revenue").locale("en-US"));
    }
    //#endregion tables/summaries/4
}
