//! The samples of docs/rust/tables/ternary-filter.md.

pub mod usage {
    //#region tables/ternary-filter/1
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TernaryFilter, TextColumn};

    use crate::models::{Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required().max_length(20),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table
                .columns((TextColumn::new(Order::number).searchable(),))
                .filters((TernaryFilter::new(Order::shipped_at)
                    .label("Shipped")
                    .placeholder("Shipped or not")
                    .true_label("Shipped")
                    .false_label("Not shipped yet"),))
        }
    }
    //#endregion tables/ternary-filter/1
}

pub mod default {
    use crate::models::Product;
    use halogen::table::{Table, TernaryFilter};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.filters((
            //#region tables/ternary-filter/3
            TernaryFilter::<Product>::new(Product::featured)
                .label("On the home page")
                .default(true),
            //#endregion tables/ternary-filter/3
        ))
    }
}

pub mod ternaryfilterquery {
    //#region tables/ternary-filter/4
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TernaryFilter, TextColumn};
    use laravel::db::Builder;

    use crate::models::{Customer, CustomerPolicy, User};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((TextInput::new(Customer::name).required().max_length(255),))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table
                .columns((TextColumn::new(Customer::name).searchable(),))
                .filters((TernaryFilter::query("has_orders")
                    .label("Has ordered")
                    .true_label("Has ordered")
                    .false_label("Never ordered"),))
        }

        /// "Has ordered": the customers with an order, or with no, those without any.
        #[ternary("has_orders")]
        fn has_orders(
            query: Builder<Customer>,
            _user: &User,
            value: Option<bool>,
        ) -> Builder<Customer> {
            match value {
                Some(true) => query.has(Customer::orders),
                Some(false) => query.doesnt_have(Customer::orders),
                None => query,
            }
        }
    }
    //#endregion tables/ternary-filter/4
}
