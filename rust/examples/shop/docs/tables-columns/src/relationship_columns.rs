//! The samples of docs/tables/relationship-columns.md.

pub mod usage {
    //#region tables/relationship-columns/1
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, Order, OrderItem, OrderPolicy};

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
            table.columns((
                TextColumn::new(Order::number).searchable(),
                TextColumn::relationship(Order::customer, Customer::name)
                    .label("Customer")
                    .sortable()
                    .searchable(),
                TextColumn::count(Order::items).label("Lines").sortable(),
                TextColumn::sum(Order::items, OrderItem::quantity).label("Units"),
            ))
        }
    }
    //#endregion tables/relationship-columns/1
}

pub mod textcolumnrelationship {
    use halogen::form::Form;
    use halogen::table::*;

    use crate::models::*;

    #[halogen::resource(model = Order, policy = OrderPolicy)]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([
                //#region tables/relationship-columns/2
                TextColumn::relationship(Order::customer, Customer::name)
                    .label("Customer"),
                //#endregion tables/relationship-columns/2
            ])
        }
    }
}

pub mod peek {
    use halogen::form::Form;
    use halogen::table::*;

    use crate::models::*;

    #[halogen::resource(model = Order, policy = OrderPolicy)]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((
                TextColumn::new(Order::number),
                //#region tables/relationship-columns/peek
                TextColumn::relationship(Order::customer, Customer::name)
                    .label("Customer")
                    .peek(),
                //#endregion tables/relationship-columns/peek
            ))
        }
    }
}

pub mod peek_with {
    use halogen::form::Form;
    use halogen::table::*;

    use crate::models::*;

    #[halogen::resource(model = Order, policy = OrderPolicy)]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((
                TextColumn::new(Order::number),
                //#region tables/relationship-columns/peek-with
                TextColumn::relationship(Order::customer, Customer::name)
                    .label("Customer")
                    .peek_with(|customer| {
                        customer
                            .entry(Customer::email)
                            .entry(Customer::phone)
                            .entry(Customer::country)
                    }),
                //#endregion tables/relationship-columns/peek-with
            ))
        }
    }
}

pub mod related_list {
    use halogen::form::Form;
    use halogen::table::*;

    use crate::models::*;

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((
                TextColumn::new(Customer::name),
                //#region tables/relationship-columns/list
                TextColumn::relationship(Customer::orders, Order::number)
                    .label("Orders")
                    .limit_list(2),
                //#endregion tables/relationship-columns/list
            ))
        }
    }
}

pub mod join_row {
    use crate::models::{ProductTag, Tag};
    use halogen::table::*;
    fn table(table: Table<Tag>) -> Table<Tag> {
        table.columns((
            //#region tables/relationship-columns/join-row
            TextColumn::new(Tag::name),
            TextColumn::join_row(ProductTag::curated).label("Chosen by the team"),
            //#endregion tables/relationship-columns/join-row
        ))
    }
}

pub mod textcolumncount {
    use halogen::form::Form;
    use halogen::table::*;

    use crate::models::*;

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns([
                //#region tables/relationship-columns/3
                TextColumn::count(Customer::orders)
                    .label("Orders")
                    .sortable(),
                //#endregion tables/relationship-columns/3
            ])
        }
    }
}

pub mod textcolumnexists {
    use halogen::form::Form;
    use halogen::table::*;

    use crate::models::*;

    #[halogen::resource(model = Product, policy = ProductPolicy)]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns([
                //#region tables/relationship-columns/4
                TextColumn::exists(Product::order_items).label("Ever sold"),
                //#endregion tables/relationship-columns/4
            ])
        }
    }
}

pub mod textcolumnsum {
    use halogen::form::Form;
    use halogen::table::*;

    use crate::models::*;

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns([
                //#region tables/relationship-columns/5
                TextColumn::sum(Customer::orders, Order::total)
                    .label("Spent")
                    .money("USD"),
                //#endregion tables/relationship-columns/5
            ])
        }
    }
}

pub mod textcolumnavg {
    use halogen::form::Form;
    use halogen::table::*;

    use crate::models::*;

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns([
                //#region tables/relationship-columns/6
                TextColumn::avg(Customer::orders, Order::total)
                    .label("Average order")
                    .money("USD"),
                //#endregion tables/relationship-columns/6
            ])
        }
    }
}

pub mod textcolumnmax {
    use halogen::form::Form;
    use halogen::table::*;

    use crate::models::*;

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns([
                //#region tables/relationship-columns/max
                TextColumn::min(Customer::orders, Order::placed_at)
                    .label("First order")
                    .date(),
                TextColumn::max(Customer::orders, Order::placed_at)
                    .label("Last order")
                    .date(),
                //#endregion tables/relationship-columns/max
            ])
        }
    }
}

pub mod sort_by_a_total {
    use halogen::form::Form;
    use halogen::table::*;

    use crate::models::*;

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns([
                //#region tables/relationship-columns/sort-total
                TextColumn::sum(Customer::orders, Order::total)
                    .label("Spent")
                    .money("USD")
                    .sortable(),
                //#endregion tables/relationship-columns/sort-total
            ])
        }
    }
}

pub mod open_orders {
    use halogen::form::Form;
    use halogen::table::*;

    use crate::models::*;

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns([
                //#region tables/relationship-columns/open-orders-column
                TextColumn::count(Customer::open_orders)
                    .label("Open orders")
                    .sortable(),
                //#endregion tables/relationship-columns/open-orders-column
            ])
        }
    }
}

pub mod textcolumncomputed {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns([
            //#region tables/relationship-columns/7
            TextColumn::computed("contact", |customer: &Customer| {
                customer
                    .phone
                    .clone()
                    .unwrap_or_else(|| customer.email.clone())
            })
            .sortable_by([Customer::email])
            .searchable_by([Customer::phone])
            .searchable_by([Customer::email]),
            //#endregion tables/relationship-columns/7
        ])
    }
}

pub mod lazy {
    //#region tables/relationship-columns/8
    use halogen::table::{Table, TextColumn};

    use crate::models::Order;

    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            TextColumn::new(Order::number),
            TextColumn::computed("fraud_risk", fraud_risk)
                .label("Fraud risk")
                .lazy(),
        ))
    }

    // The store's fraud rules, which take a while to run over an order.
    fn fraud_risk(order: &Order) -> &'static str {
        match order.shipping_country.as_str() {
            "US" | "CA" => "Low",
            _ if order.gift_wrap => "Review",
            _ => "Medium",
        }
    }
    //#endregion tables/relationship-columns/8
}

pub mod related {
    //#region tables/relationship-columns/related
    use halogen::table::{Table, TextColumn};

    use crate::admin::plugins::ReorderPoints;
    use crate::models::Product;

    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name),
            TextColumn::related("reorder_below", ReorderPoints)
                .label("Reorder below")
                .placeholder("Default"),
        ))
    }
    //#endregion tables/relationship-columns/related
}

pub mod loaded {
    //#region tables/relationship-columns/10
    use std::collections::HashMap;

    use halogen::table::{Table, TextColumn};
    use laravel::http::client;

    use crate::models::Order;

    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            TextColumn::new(Order::number),
            TextColumn::loaded(
                "delivery",
                |order: &Order| order.number.clone(),
                deliveries,
            )
            .placeholder("Not with the carrier"),
        ))
    }

    /// Asks the carrier where the orders `numbers` are, in one request, and returns its
    /// answers by number.
    async fn deliveries(
        numbers: Vec<String>,
    ) -> laravel::Result<HashMap<String, String>> {
        let answers = client::post("https://api.carrier.example/tracking")
            .json(numbers)
            .ensure_successful()
            .await?
            .json()?;
        Ok(answers)
    }
    //#endregion tables/relationship-columns/10
}
