//! The samples of docs/tables/filters.md.

pub mod date_filter;
pub mod filter_layout;
pub mod query_builder;
pub mod query_filter;
pub mod select_filter;
pub mod ternary_filter;

pub mod usage {
    //#region tables/filters/1
    use halogen::form::{Form, TextInput};
    use halogen::table::{DateFilter, SelectFilter, Table, TextColumn};

    use crate::models::{Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components([TextInput::new(Order::number).required()])
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number)]).filters((
                SelectFilter::new(Order::status).enum_options(),
                DateFilter::new(Order::placed_at).label("Placed"),
            ))
        }
    }
    //#endregion tables/filters/1
}

pub mod promoted {
    use crate::models::*;
    use halogen::table::{DateFilter, SelectFilter, Table, TernaryFilter, TextColumn};
    pub fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/filters/promoted
        table.columns([TextColumn::new(Order::number)]).filters((
            SelectFilter::new(Order::status).enum_options().promoted(),
            DateFilter::new(Order::placed_at).label("Placed"),
            TernaryFilter::new(Order::shipped_at).label("Shipped"),
        ))
        //#endregion tables/filters/promoted
    }
}

pub mod always_visible {
    use crate::models::*;
    use halogen::table::{DateFilter, SelectFilter, Table, TernaryFilter, TextColumn};
    pub fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/filters/always-visible
        table.columns([TextColumn::new(Order::number)]).filters((
            SelectFilter::new(Order::status)
                .enum_options()
                .always_visible(),
            DateFilter::new(Order::placed_at).label("Placed"),
            TernaryFilter::new(Order::shipped_at).label("Shipped"),
        ))
        //#endregion tables/filters/always-visible
    }
}

pub mod name {
    use crate::models::*;
    use halogen::table::{DateFilter, Table, TernaryFilter, TextColumn};
    fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/filters/name
        table.columns([TextColumn::new(Order::number)]).filters((
            TernaryFilter::new(Order::shipped_at)
                .name("shipped")
                .label("Shipped"),
            DateFilter::new(Order::shipped_at).label("Shipped on"),
        ))
        //#endregion tables/filters/name
    }
}

pub mod visible_for {
    use crate::models::*;
    use halogen::table::{Table, TernaryFilter, TextColumn};
    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name)]).filters([
            //#region tables/filters/visible-for
            TernaryFilter::new(Product::cost)
                .label("Has a cost")
                .visible_for(ProductPolicy::view_cost),
            //#endregion tables/filters/visible-for
        ])
    }
}
