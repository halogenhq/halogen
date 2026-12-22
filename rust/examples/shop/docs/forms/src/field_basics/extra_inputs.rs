//! The samples of docs/forms/fields.md.

pub mod add_input_resources_form {
    //#region forms/field-basics/extra-inputs-1
    use halogen::form::{DateTimePicker, Form, Operation, Select, TextInput, Toggle};
    use halogen::table::{Table, TextColumn};
    use laravel::mail::{self, Message};
    use serde::{Deserialize, Serialize};

    use crate::models::{Customer, Order, OrderPolicy, User};

    /// What the order form asks besides the order's columns.
    #[derive(halogen::Input, Serialize, Deserialize)]
    pub struct OrderInput {
        /// Whether the customer gets an email that confirms the order.
        #[serde(default)]
        pub send_confirmation: bool,
    }

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        input = OrderInput,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::number)
                    .prefix("#")
                    .required()
                    .max_length(20),
                Select::relationship(Order::customer_id, Customer::name)
                    .searchable()
                    .required(),
                TextInput::new(Order::total)
                    .prefix("$")
                    .required()
                    .min_value(0.0),
                TextInput::new(Order::shipping_country)
                    .required()
                    .max_length(100),
                DateTimePicker::new(Order::placed_at).required(),
                Toggle::new(OrderInput::send_confirmation)
                    .label("Email the customer a confirmation")
                    .default(true)
                    .visible_on(Operation::Create),
            ))
        }

        /// Mails the customer their order's confirmation, unless the team turned it off.
        async fn after_create(
            order: &Order,
            input: &OrderInput,
            _user: &User,
        ) -> laravel::Result<()> {
            if !input.send_confirmation {
                return Ok(());
            }
            let Some(customer) = Customer::find(order.customer_id).await? else {
                return Ok(());
            };
            let message = Message::new()
                .subject(format!("Your order #{}", order.number))
                .text(format!("Hi {},\n\nThanks for your order.", customer.name));
            mail::to(&customer.email).queue(message).await
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }
    //#endregion forms/field-basics/extra-inputs-1
}

pub mod confirm_value_typed_twice {
    //#region forms/field-basics/extra-inputs-2
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use serde::{Deserialize, Serialize};

    use crate::models::{Customer, CustomerPolicy};

    /// The address typed again, which nothing stores.
    #[derive(halogen::Input, Serialize, Deserialize)]
    pub struct CustomerInput {
        #[serde(default)]
        pub email_confirmation: String,
    }

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        input = CustomerInput,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((
                TextInput::new(Customer::name).required().max_length(255),
                TextInput::new(Customer::email)
                    .email()
                    .required()
                    .unique()
                    .confirmed(),
                TextInput::new(CustomerInput::email_confirmation)
                    .label("Confirm email")
                    .email()
                    .required(),
                TextInput::new(Customer::country).required().max_length(100),
            ))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name).searchable(),))
        }
    }
    //#endregion forms/field-basics/extra-inputs-2
}
