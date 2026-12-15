//! The samples of docs/rust/forms/live-fields.md.

pub mod run_hook_field_changes {
    //#region forms/live-fields/1
    use halogen::form::{Form, FormState, Select, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, Order, OrderPolicy, User};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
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
                    .label("Customer")
                    .searchable()
                    .required()
                    .after_state_updated(fill_shipping_country),
                TextInput::new(Order::shipping_country)
                    .required()
                    .max_length(100),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }

    /// An order ships to where its customer lives, which the team can change for a gift.
    async fn fill_shipping_country(
        state: &mut FormState<Order>,
        _user: &User,
    ) -> laravel::Result<()> {
        if let Some(customer) = state.get(Order::customer_id)
            && let Some(customer) = Customer::find(customer).await?
        {
            state.set(Order::shipping_country, customer.country);
        }
        Ok(())
    }
    //#endregion forms/live-fields/1
}

pub mod choose_field_sends_state {
    //#region forms/live-fields/2
    use std::time::Duration;

    use halogen::form::{Form, FormState, TextInput};

    use crate::models::{Order, User};

    async fn normalize_number(
        state: &mut FormState<Order>,
        _user: &User,
    ) -> laravel::Result<()> {
        if let Some(number) = state.get(Order::number) {
            state.set(Order::number, number.trim().to_owned());
        }
        Ok(())
    }

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number)
            .live_debounced(Duration::from_millis(500))
            .after_state_updated(normalize_number),))
    }
    //#endregion forms/live-fields/2
}

pub mod fill_items_fields {
    //#region forms/live-fields/3
    use halogen::form::{Form, FormState, Repeater, Select, TextInput};

    use crate::models::{Order, OrderItem, Product, User};

    /// A line starts at its product's price, which the team can lower for a discount.
    async fn fill_unit_price(
        state: &mut FormState<OrderItem>,
        _user: &User,
    ) -> laravel::Result<()> {
        if let Some(product) = state.get(OrderItem::product_id)
            && let Some(product) = Product::find(product).await?
        {
            state.set(OrderItem::unit_price, product.price);
        }
        Ok(())
    }
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((Repeater::has_many(Order::items).schema(
            |item: Form<OrderItem>| {
                item.components((
                    Select::relationship(OrderItem::product_id, Product::name)
                        .required()
                        .after_state_updated(fill_unit_price),
                    TextInput::new(OrderItem::quantity).required().min_value(1),
                    TextInput::new(OrderItem::unit_price).prefix("$").required(),
                ))
            },
        ),))
    }
    //#endregion forms/live-fields/3
}
