//! The samples of docs/rust/resources/replacing-writes.md.

pub mod replace_creation {
    //#region resources/replacing-writes/1
    use halogen::form::{DateTimePicker, Form, FormData, Select, TextInput};
    use halogen::table::{Table, TextColumn};
    use laravel::model::create;
    use laravel::time::Timestamp;

    use crate::models::{Customer, Order, OrderPolicy, User};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        /// An order entered by the team takes the next number, as the store's own orders
        /// do.
        async fn create_record(
            data: FormData<Order>,
            _user: &User,
        ) -> laravel::Result<Order> {
            create!(Order {
                customer_id: data.get(Order::customer_id).unwrap_or_default(),
                number: next_number().await?,
                total: data.get(Order::total).unwrap_or_default(),
                shipping_country: data.get(Order::shipping_country).unwrap_or_default(),
                placed_at: data.get(Order::placed_at).unwrap_or_else(Timestamp::now),
            })
            .await
        }

        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                Select::relationship(Order::customer_id, Customer::name).required(),
                TextInput::new(Order::total)
                    .prefix("$")
                    .required()
                    .min_value(0.0),
                TextInput::new(Order::shipping_country)
                    .required()
                    .max_length(100),
                DateTimePicker::new(Order::placed_at).required(),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }

    /// The number after the last order's.
    async fn next_number() -> laravel::Result<String> {
        let last = Order::query().order_by(Order::id.desc()).first().await?;
        let last = last
            .and_then(|order| order.number.parse::<u64>().ok())
            .unwrap_or(10_000);
        Ok((last + 1).to_string())
    }
    //#endregion resources/replacing-writes/1
}

pub mod replace_saving_deletion {
    //#region resources/replacing-writes/2
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use laravel::model::update;

    use crate::models::{Customer, CustomerPolicy, User};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        /// Erases the customer's personal data and keeps the row that their orders point
        /// to.
        async fn delete_record(
            mut customer: Customer,
            _user: &User,
        ) -> laravel::Result<()> {
            let email = format!("erased-{}@shop.invalid", customer.id);
            update!(customer {
                name: "Erased customer".to_owned(),
                email,
                phone: None
            })
            .await
        }

        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((TextInput::new(Customer::name).required().max_length(255),))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name).sortable().searchable(),))
        }
    }
    //#endregion resources/replacing-writes/2
}

pub mod replace_one_actions_write {
    //#region resources/replacing-writes/3
    use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use laravel::model::update;

    use crate::models::{Customer, CustomerPolicy, User};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.group(
                ActionGroup::new()
                    .add::<EditAction>()
                    .add_with::<DeleteAction>(DeleteAction::delete_with(Self::erase)),
            )
        }

        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((TextInput::new(Customer::name).required().max_length(255),))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name).sortable().searchable(),))
        }
    }

    impl CustomerResource {
        async fn erase(mut customer: Customer, _user: &User) -> laravel::Result<()> {
            let email = format!("erased-{}@shop.invalid", customer.id);
            update!(customer {
                name: "Erased customer".to_owned(),
                email,
                phone: None
            })
            .await
        }
    }
    //#endregion resources/replacing-writes/3
}
