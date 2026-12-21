//! The samples of docs/tables/icon-column.md.

pub mod trend {
    use halogen::form::Form;
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, CustomerPolicy};

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form
        }

        //#region tables/icon-column/sparkline-column-1
        fn table(table: Table<Customer>) -> Table<Customer> {
            use halogen::table::SparklineColumn;
            use halogen::widgets::Interval;

            use crate::models::Order;

            table.columns((
                TextColumn::new(Customer::name),
                SparklineColumn::trend(Customer::orders, Order::placed_at)
                    .per(Interval::Month)
                    .last(12)
                    .label("Orders per month"),
            ))
        }
        //#endregion tables/icon-column/sparkline-column-1
    }
}

pub mod sum {
    use halogen::form::Form;
    use halogen::table::{SparklineColumn, Table};
    use halogen::widgets::Interval;

    use crate::models::{Customer, CustomerPolicy, Order};

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((
                //#region tables/icon-column/sparkline-column-2
                SparklineColumn::trend(Customer::orders, Order::placed_at)
                    .sum(Order::total)
                    .per(Interval::Month)
                    .last(12)
                    .label("Spent per month"),
                //#endregion tables/icon-column/sparkline-column-2
            ))
        }
    }
}

pub mod loaded {
    use std::collections::HashMap;

    use halogen::table::{SparklineColumn, Table};

    use crate::models::Product;

    async fn daily_views(products: Vec<i64>) -> laravel::Result<HashMap<i64, Vec<f64>>> {
        Ok(products.into_iter().map(|id| (id, vec![0.0; 30])).collect())
    }

    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/icon-column/sparkline-column-3
            SparklineColumn::loaded("views", |product: &Product| product.id, daily_views)
                .placeholder("No visits yet"),
            //#endregion tables/icon-column/sparkline-column-3
        ))
    }
}
