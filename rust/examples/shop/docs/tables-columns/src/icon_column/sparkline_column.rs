//! The samples of docs/tables/sparkline-column.md.

pub mod trend {
    //#region tables/sparkline-column/1
    use halogen::form::{Form, TextInput};
    use halogen::table::{SparklineColumn, Table, TextColumn};
    use halogen::widgets::Interval;

    use crate::models::{Customer, CustomerPolicy, Order};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((TextInput::new(Customer::name).required(),))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((
                TextColumn::new(Customer::name),
                SparklineColumn::trend(Customer::orders, Order::placed_at)
                    .per(Interval::Month)
                    .last(12)
                    .label("Orders per month"),
            ))
        }
    }
    //#endregion tables/sparkline-column/1
}

pub mod weeks {
    use halogen::form::Form;
    use halogen::table::{SparklineColumn, Table, TextColumn};
    use halogen::widgets::Interval;

    use crate::models::{Customer, CustomerPolicy, Order};

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((
                TextColumn::new(Customer::name),
                //#region tables/sparkline-column/weeks
                SparklineColumn::trend(Customer::orders, Order::placed_at)
                    .per(Interval::Week)
                    .last(8)
                    .label("Orders per week"),
                //#endregion tables/sparkline-column/weeks
            ))
        }
    }
}

pub mod sum {
    use halogen::form::Form;
    use halogen::table::{SparklineColumn, Table, TextColumn};
    use halogen::widgets::Interval;

    use crate::models::{Customer, CustomerPolicy, Order};

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((
                TextColumn::new(Customer::name),
                //#region tables/sparkline-column/sum
                SparklineColumn::trend(Customer::orders, Order::placed_at)
                    .sum(Order::total)
                    .per(Interval::Month)
                    .last(12)
                    .label("Spent per month"),
                //#endregion tables/sparkline-column/sum
            ))
        }
    }
}

pub mod color {
    use halogen::form::Form;
    use halogen::table::{SparklineColumn, Table, TextColumn};
    use halogen::widgets::Interval;

    use crate::models::{Customer, CustomerPolicy, Order};

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            use halogen::Color;

            table.columns((
                TextColumn::new(Customer::name),
                //#region tables/sparkline-column/color
                SparklineColumn::trend(Customer::orders, Order::placed_at)
                    .color(Color::Success)
                    .per(Interval::Month)
                    .last(12)
                    .label("Orders per month"),
                //#endregion tables/sparkline-column/color
            ))
        }
    }
}

pub mod loaded {
    //#region tables/sparkline-column/loaded
    use std::collections::HashMap;

    use halogen::table::{SparklineColumn, Table, TextColumn};
    use laravel::http::client;

    use crate::models::Product;

    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name),
            SparklineColumn::loaded("views", |product: &Product| product.id, daily_views)
                .placeholder("No visits yet"),
        ))
    }

    /// Asks the analytics service for the daily visits of `products`, in one request, and
    /// returns its answers by key.
    async fn daily_views(products: Vec<i64>) -> laravel::Result<HashMap<i64, Vec<f64>>> {
        let views = client::post("https://api.analytics.example/daily-views")
            .json(products)
            .ensure_successful()
            .await?
            .json()?;
        Ok(views)
    }
    //#endregion tables/sparkline-column/loaded
}
