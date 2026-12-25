//! The samples of docs/infolists/sparkline-entry.md.

pub mod trend {
    //#region infolists/sparkline-entry/1
    use halogen::entries::{Infolist, SparklineEntry};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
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

        fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
            infolist.components((SparklineEntry::trend(
                Customer::orders,
                Order::placed_at,
            )
            .per(Interval::Month)
            .last(12)
            .label("Orders per month"),))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name),))
        }
    }
    //#endregion infolists/sparkline-entry/1
}

pub mod days {
    use halogen::entries::{Infolist, SparklineEntry};
    use halogen::form::Form;
    use halogen::table::Table;

    use crate::models::{Customer, CustomerPolicy, Order};

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
            infolist.components((
                //#region infolists/sparkline-entry/days
                SparklineEntry::trend(Customer::orders, Order::placed_at)
                    .label("Orders in the last 30 days"),
                //#endregion infolists/sparkline-entry/days
            ))
        }

        fn form(form: Form<Customer>) -> Form<Customer> {
            form
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table
        }
    }
}

pub mod sum {
    use halogen::entries::{Infolist, SparklineEntry};
    use halogen::form::Form;
    use halogen::table::Table;
    use halogen::widgets::Interval;

    use crate::models::{Customer, CustomerPolicy, Order};

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
            infolist.components((
                //#region infolists/sparkline-entry/sum
                SparklineEntry::trend(Customer::orders, Order::placed_at)
                    .sum(Order::total)
                    .per(Interval::Month)
                    .last(12)
                    .label("Spent per month"),
                //#endregion infolists/sparkline-entry/sum
            ))
        }

        fn form(form: Form<Customer>) -> Form<Customer> {
            form
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table
        }
    }
}

pub mod color {
    use halogen::Color;
    use halogen::entries::{Infolist, SparklineEntry};
    use halogen::form::Form;
    use halogen::table::Table;
    use halogen::widgets::Interval;

    use crate::models::{Customer, CustomerPolicy, Order};

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
            infolist.components((
                //#region infolists/sparkline-entry/color
                SparklineEntry::trend(Customer::orders, Order::placed_at)
                    .per(Interval::Month)
                    .last(12)
                    .color(Color::Success)
                    .label("Orders per month"),
                //#endregion infolists/sparkline-entry/color
            ))
        }

        fn form(form: Form<Customer>) -> Form<Customer> {
            form
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table
        }
    }
}

pub mod loaded {
    //#region infolists/sparkline-entry/loaded
    use std::collections::HashMap;

    use halogen::entries::{Infolist, SparklineEntry};
    use laravel::http::client;

    use crate::models::Product;

    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((SparklineEntry::loaded(
            "views",
            |product: &Product| product.id,
            daily_views,
        )
        .label("Visits a day")
        .placeholder("No visits yet"),))
    }

    async fn daily_views(products: Vec<i64>) -> laravel::Result<HashMap<i64, Vec<f64>>> {
        let answers = client::post("https://analytics.example/daily-views")
            .json(products)
            .ensure_successful()
            .await?
            .json()?;
        Ok(answers)
    }
    //#endregion infolists/sparkline-entry/loaded
}
