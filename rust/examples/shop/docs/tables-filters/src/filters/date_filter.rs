//! The samples of docs/tables/filters.md.

pub mod usage {
    use crate::models::*;
    use halogen::table::{DateFilter, Table, TextColumn};
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number)]).filters([
            //#region tables/filters/date-filter-1
            DateFilter::new(Order::placed_at).label("Placed"),
            //#endregion tables/filters/date-filter-1
        ])
    }
}

pub mod time {
    use crate::models::*;
    use halogen::table::{DateFilter, Table, TextColumn};
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number)]).filters([
            //#region tables/filters/date-filter-5
            DateFilter::new(Order::placed_at).label("Placed").time(),
            //#endregion tables/filters/date-filter-5
        ])
    }
}

pub mod opens_on_a_range {
    use crate::models::*;
    use halogen::table::{DateFilter, DateRange, Table, TextColumn};
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number)]).filters([
            //#region tables/filters/date-filter-default
            DateFilter::new(Order::placed_at)
                .label("Placed")
                .default(DateRange::Last7Days),
            //#endregion tables/filters/date-filter-default
        ])
    }
}
