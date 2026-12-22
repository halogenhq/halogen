//! The samples of docs/forms/sections.md.

pub mod usage {
    //#region forms/sections/wizard-1
    use halogen::Icon;
    use halogen::form::{
        DateTimePicker, Form, Operation, Repeater, Select, Step, TableColumn, TextInput,
        Textarea, Wizard,
    };
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, Order, OrderItem, OrderPolicy, Product};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            let items = Repeater::has_many(Order::items)
                .schema(|item: Form<OrderItem>| {
                    item.components((
                        Select::relationship(OrderItem::product_id, Product::name)
                            .required(),
                        TextInput::new(OrderItem::quantity).required().min_value(1),
                        TextInput::new(OrderItem::unit_price).prefix("$").required(),
                    ))
                })
                .table([
                    TableColumn::new("Product"),
                    TableColumn::new("Quantity").width("8rem"),
                    TableColumn::new("Unit price").width("10rem"),
                ])
                .min_items(1);

            form.components((Wizard::new()
                .skippable_on(Operation::Edit)
                .submit_label("Place order")
                .step(
                    Step::new("Customer")
                        .description("Who the order is for, and where it ships.")
                        .icon(Icon::User)
                        .schema((
                            Select::relationship(Order::customer_id, Customer::name)
                                .searchable()
                                .required(),
                            TextInput::new(Order::shipping_country)
                                .required()
                                .max_length(100),
                        )),
                )
                .step(Step::new("Items").icon(Icon::Package).schema((items,)))
                .step(
                    Step::new("Review").icon(Icon::Receipt).columns(2).schema((
                        TextInput::new(Order::number)
                            .prefix("#")
                            .required()
                            .unique(),
                        TextInput::new(Order::total)
                            .prefix("$")
                            .required()
                            .min_value(0.0),
                        DateTimePicker::new(Order::placed_at).required(),
                        Textarea::new(Order::notes).rows(3).column_span_full(),
                    )),
                ),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }
    //#endregion forms/sections/wizard-1

    pub fn form(form: halogen::form::Form<Order>) -> halogen::form::Form<Order> {
        <OrderResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod completed_icon {
    //#region forms/sections/wizard-2
    use halogen::Icon;
    use halogen::form::*;

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((Wizard::new()
            .start_on_step(2)
            .completed_icon(Icon::CircleCheck)
            .step(
                Step::new("Customer")
                    .schema((TextInput::new(Order::shipping_country).required(),)),
            )
            .step(
                Step::new("Review").schema((TextInput::new(Order::total).required(),)),
            ),))
    }
    //#endregion forms/sections/wizard-2
}

pub mod stepafter_validation {
    //#region forms/sections/wizard-3
    use halogen::form::{Form, FormState, Select, Step, TextInput, Wizard};

    use crate::models::{Customer, Order, User};

    async fn ship_to_customer(
        state: &mut FormState<Order>,
        _user: &User,
    ) -> laravel::Result<()> {
        if let Some(id) = state.get(Order::customer_id)
            && let Some(customer) = Customer::find(id).await?
        {
            state.set(Order::shipping_country, customer.country);
        }
        Ok(())
    }

    fn form(form: Form<Order>) -> Form<Order> {
        form.components((Wizard::new()
            .step(
                Step::new("Customer")
                    .schema((Select::relationship(Order::customer_id, Customer::name)
                        .required(),))
                    .after_validation(ship_to_customer),
            )
            .step(
                Step::new("Shipping")
                    .schema((TextInput::new(Order::shipping_country).required(),)),
            ),))
    }
    //#endregion forms/sections/wizard-3
}
