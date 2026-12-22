//! The samples of docs/tables/filters.md.

pub mod usage {
    use crate::models::*;
    use halogen::table::{Table, TernaryFilter, TextColumn};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name),)).filters((
            //#region tables/filters/ternary-filter-3
            TernaryFilter::new(Product::featured),
            //#endregion tables/filters/ternary-filter-3
        ))
    }
}

pub mod labels {
    use crate::models::*;
    use halogen::table::{Table, TernaryFilter, TextColumn};
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number),)).filters((
            //#region tables/filters/ternary-filter-1
            TernaryFilter::new(Order::shipped_at)
                .label("Shipped")
                .placeholder("Shipped or not")
                .true_label("Shipped")
                .false_label("Not shipped yet"),
            //#endregion tables/filters/ternary-filter-1
        ))
    }
}

pub mod default {
    use crate::models::*;
    use halogen::table::{Table, TernaryFilter, TextColumn};
    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name),)).filters((
            //#region tables/filters/ternary-filter-default
            TernaryFilter::new(Product::featured).default(true),
            //#endregion tables/filters/ternary-filter-default
        ))
    }
}

pub mod ternaryfilterquery {
    use halogen::form::Form;
    use halogen::table::{Table, TernaryFilter, TextColumn};
    use laravel::db::Builder;

    use crate::models::*;

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name),)).filters((
                //#region tables/filters/ternary-filter-4
                TernaryFilter::query("has_orders")
                    .label("Has ordered")
                    .query_with(|query: Builder<Customer>, _user: &User, value| {
                        if value {
                            query.has(Customer::orders)
                        } else {
                            query.doesnt_have(Customer::orders)
                        }
                    }),
                //#endregion tables/filters/ternary-filter-4
            ))
        }
    }
}
