//! The samples of docs/tables/sorting-and-pagination.md.

pub mod let_users_sort_column {
    //#region tables/search/sort-1
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required(),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((
                TextColumn::new(Order::number),
                TextColumn::relationship(Order::customer, Customer::name)
                    .label("Customer")
                    .sortable(),
                TextColumn::new(Order::total).money("USD").sortable(),
            ))
        }
    }
    //#endregion tables/search/sort-1
}

pub mod default_sort {
    use crate::models::*;
    use halogen::table::{SortDirection, Table, TextColumn};
    pub fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/sorting-and-pagination/default-sort
        table
            .columns((
                TextColumn::new(Order::number),
                TextColumn::new(Order::placed_at).date_time().sortable(),
            ))
            .default_sort(Order::placed_at, SortDirection::Desc)
        //#endregion tables/sorting-and-pagination/default-sort
    }
}

pub mod set_default_order {
    use crate::models::*;
    use halogen::table::{Sort, Table, TextColumn};
    pub fn table(table: Table<Customer>) -> Table<Customer> {
        //#region tables/search/sort-2
        table
            .columns((
                TextColumn::new(Customer::country),
                TextColumn::new(Customer::name),
            ))
            .default_sort_by([Sort::asc(Customer::country), Sort::asc(Customer::name)])
        //#endregion tables/search/sort-2
    }
}

pub mod sort_order_no_column {
    use crate::models::*;
    use halogen::table::{Sort, SortDirection, Table, TextColumn};
    use laravel::db::{Builder, Direction, expr};
    pub fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/search/sort-3
        table
            .columns((
                TextColumn::new(Order::number),
                TextColumn::new(Order::shipped_at).date_time(),
            ))
            .default_sort_by([Sort::named("waiting_first", SortDirection::Desc)
                .order_with(|query: Builder<Order>, direction: Direction| {
                    query
                        .order_by(expr(Order::shipped_at.is_null()).order(direction))
                        .order_by(Order::placed_at.expr().order(direction))
                })])
        //#endregion tables/search/sort-3
    }
}

pub mod put_empty_values_first {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            TextColumn::new(Order::number),
            //#region tables/search/sort-4
            TextColumn::new(Order::shipped_at)
                .date_time()
                .sortable()
                .sort_nulls(Nulls::First),
            //#endregion tables/search/sort-4
        ))
    }
}

pub mod sort_codes_characters {
    use crate::models::*;
    use halogen::table::*;
    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([
            //#region tables/search/sort-5
            TextColumn::new(Product::sku)
                .sortable()
                .sort_collation(Collation::Binary),
            //#endregion tables/search/sort-5
        ])
    }
}
