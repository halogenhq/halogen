//! The samples of docs/forms/conditional-fields.md.

pub mod run_hook_field_changes {
    //#region forms/expressions/live-fields-1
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
            table.columns([TextColumn::new(Order::number).searchable()])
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
    //#endregion forms/expressions/live-fields-1

    pub fn form(form: Form<Order>) -> Form<Order> {
        <OrderResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod choose_field_sends_state {
    //#region forms/expressions/live-fields-2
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
        form.components([TextInput::new(Order::number)
            .live_debounced(Duration::from_millis(500))
            .after_state_updated(normalize_number)])
    }
    //#endregion forms/expressions/live-fields-2
}

pub mod change_field_state {
    //#region forms/expressions/live-state
    use halogen::form::{
        Form, FormState, Select, TextInput, Textarea, TimePicker, Toggle,
    };

    use crate::models::{Order, User};

    const METHODS: [(&str, &str); 3] = [
        ("standard", "Standard"),
        ("express", "Express"),
        ("pickup", "Pickup"),
    ];

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::shipping_country)
                .live_on_blur()
                .after_state_updated(limit_shipping),
            Select::new(Order::shipping_method).options(METHODS),
            TimePicker::new(Order::deliver_after),
            Toggle::new(Order::gift_wrap),
            Textarea::new(Order::notes),
        ))
    }

    /// Offers less for a parcel that leaves the country.
    async fn limit_shipping(
        state: &mut FormState<Order>,
        _user: &User,
    ) -> laravel::Result<()> {
        let abroad = state
            .get(Order::shipping_country)
            .is_some_and(|country| !country.is_empty() && country != "United States");
        let methods = if abroad { &METHODS[..1] } else { &METHODS[..] };
        state.set_options(Order::shipping_method, methods.iter().copied())?;
        state.set_hidden(Order::deliver_after, abroad);
        state.set_disabled(Order::gift_wrap, abroad);
        state.set_required(Order::notes, abroad);
        Ok(())
    }
    //#endregion forms/expressions/live-state
}

pub mod fill_items_fields {
    //#region forms/expressions/live-fields-3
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
        form.components([Repeater::has_many(Order::items).schema(
            |item: Form<OrderItem>| {
                item.components((
                    Select::relationship(OrderItem::product_id, Product::name)
                        .required()
                        .after_state_updated(fill_unit_price),
                    TextInput::new(OrderItem::quantity).required().min_value(1),
                    TextInput::new(OrderItem::unit_price).prefix("$").required(),
                ))
            },
        )])
    }
    //#endregion forms/expressions/live-fields-3
}

pub mod add_up_a_repeater {
    //#region forms/expressions/running-total
    use std::time::Duration;

    use halogen::form::{Form, FormState, Repeater, Select, TableColumn, TextInput};
    use laravel::numeric::Decimal;

    use crate::models::{Order, OrderItem, Product, User};

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            Repeater::has_many(Order::items)
                .schema(|item: Form<OrderItem>| {
                    item.components((
                        Select::relationship(OrderItem::product_id, Product::name)
                            .label("Product")
                            .required(),
                        TextInput::new(OrderItem::quantity).required().min_value(1),
                        TextInput::new(OrderItem::unit_price).prefix("$").required(),
                    ))
                })
                .table([
                    TableColumn::new("Product"),
                    TableColumn::new("Quantity"),
                    TableColumn::new("Unit price"),
                ])
                .live_debounced(Duration::from_millis(500))
                .after_state_updated(add_up),
            TextInput::new(Order::total)
                .prefix("$")
                .default(Decimal::from(0))
                .read_only(),
        ))
    }

    async fn add_up(state: &mut FormState<Order>, _user: &User) -> laravel::Result<()> {
        let items = state.items(Order::items);
        let total: Decimal = items
            .iter()
            .filter_map(|item| {
                let quantity = item.get(OrderItem::quantity)?;
                Some(item.get(OrderItem::unit_price)? * Decimal::from(quantity))
            })
            .sum();
        state.set(Order::total, total);
        Ok(())
    }
    //#endregion forms/expressions/running-total
}

pub mod set_the_items_of_a_repeater {
    //#region forms/expressions/fill-items
    use halogen::form::{Form, FormState, Repeater, TextInput};

    use crate::models::{Address, Customer, User};

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::country)
                .required()
                .live_on_blur()
                .after_state_updated(fill_addresses),
            Repeater::new(Customer::addresses).schema(|address: Form<Address>| {
                address.components((
                    TextInput::new(Address::label).required(),
                    TextInput::new(Address::street).required(),
                    TextInput::new(Address::city).required(),
                    TextInput::new(Address::country).required(),
                ))
            }),
        ))
    }

    async fn fill_addresses(
        state: &mut FormState<Customer>,
        _user: &User,
    ) -> laravel::Result<()> {
        if let Some(country) = state.get(Customer::country) {
            for address in state.items_mut(Customer::addresses).iter_mut() {
                if address.get(Address::country).is_none() {
                    address.set(Address::country, country.clone());
                }
            }
        }
        Ok(())
    }
    //#endregion forms/expressions/fill-items
}

pub mod add_and_remove_items {
    //#region forms/expressions/add-items
    use halogen::form::{Form, FormState, Repeater, Select, TextInput};

    use crate::models::{Customer, Order, OrderItem, Product, User};

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            Select::relationship(Order::customer_id, Customer::name)
                .required()
                .after_state_updated(repeat_last_order),
            Repeater::has_many(Order::items).schema(|item: Form<OrderItem>| {
                item.components((
                    Select::relationship(OrderItem::product_id, Product::name).required(),
                    TextInput::new(OrderItem::quantity).required().default(1),
                    TextInput::new(OrderItem::unit_price).prefix("$").required(),
                ))
            }),
        ))
    }

    async fn repeat_last_order(
        state: &mut FormState<Order>,
        _user: &User,
    ) -> laravel::Result<()> {
        let Some(customer) = state.get(Order::customer_id) else {
            return Ok(());
        };
        let last = Order::query()
            .filter(Order::customer_id.eq(customer))
            .latest(Order::placed_at)
            .first()
            .await?;
        let Some(last) = last else {
            return Ok(());
        };
        let items = OrderItem::query()
            .filter(OrderItem::order_id.eq(last.id))
            .get()
            .await?;

        let mut lines = state.items_mut(Order::items);
        lines.retain(|line| line.get(OrderItem::product_id).is_some());
        if !lines.is_empty() {
            return Ok(());
        }
        for item in items {
            if let Some(line) = lines.add() {
                line.set(OrderItem::product_id, item.product_id);
                line.set(OrderItem::unit_price, item.unit_price);
            }
        }
        Ok(())
    }
    //#endregion forms/expressions/add-items
}

pub mod use_live_fields_in_a_modal {
    //#region forms/expressions/live-fields-4
    use halogen::form::{FormState, Select, TextInput};
    use halogen::{Action, ActionDefinition, ActionResult, Input};
    use laravel::auth::Access;
    use serde::{Deserialize, Serialize};

    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    #[derive(Action)]
    pub struct ShipWithCarrier;

    #[derive(Input, Serialize, Deserialize)]
    pub struct ShipInput {
        pub carrier: String,
        pub tracking_number: String,
    }

    impl Action for ShipWithCarrier {
        type Model = Order;
        type User = User;
        type Input = ShipInput;

        fn definition(
            definition: ActionDefinition<Order, ShipInput>,
        ) -> ActionDefinition<Order, ShipInput> {
            definition.schema((
                Select::new(ShipInput::carrier)
                    .options([("ups", "UPS"), ("fedex", "FedEx"), ("dhl", "DHL")])
                    .required()
                    .after_state_updated(tracking_prefix),
                TextInput::new(ShipInput::tracking_number)
                    .required()
                    .max_length(40),
            ))
        }

        async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
            Ok(OrderPolicy::ship(user, order))
        }

        async fn handle(
            order: &mut Order,
            _user: &User,
            _input: ShipInput,
        ) -> laravel::Result<ActionResult> {
            order
                .update()
                .status(OrderStatus::Shipped)
                .shipped_at(laravel::now())
                .await?;
            Ok(ActionResult::success(format!(
                "Order #{} shipped.",
                order.number
            )))
        }
    }

    /// UPS numbers start with "1Z", which the team then completes from the label.
    async fn tracking_prefix(
        state: &mut FormState<ShipInput>,
        _user: &User,
    ) -> laravel::Result<()> {
        if state.get(ShipInput::carrier).as_deref() == Some("ups") {
            state.set(ShipInput::tracking_number, "1Z");
        }
        Ok(())
    }
    //#endregion forms/expressions/live-fields-4
}
