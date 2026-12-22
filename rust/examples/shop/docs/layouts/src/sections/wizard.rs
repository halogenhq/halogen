//! The samples of docs/forms/sections.md.

pub mod usage {
    //#region forms/sections/wizard-1
    use halogen::Icon;
    use halogen::form::{Form, Select, Step, TextInput, Wizard};

    use crate::models::{Customer, Order};

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((Wizard::new()
            .submit_label("Place order")
            .step(
                Step::new("Customer")
                    .description("Who the order is for, and where it ships.")
                    .icon(Icon::User)
                    .schema((
                        Select::relationship(Order::customer_id, Customer::name)
                            .label("Customer")
                            .required(),
                        TextInput::new(Order::shipping_country).required(),
                    )),
            )
            .step(Step::new("Review").icon(Icon::Receipt).columns(2).schema((
                TextInput::new(Order::number).prefix("#").required(),
                TextInput::new(Order::total).prefix("$").required(),
            ))),))
    }
    //#endregion forms/sections/wizard-1
}

pub mod completed_icon {
    //#region forms/sections/wizard-2
    use halogen::Icon;
    use halogen::form::{Form, Operation, Select, Step, TextInput, Wizard};

    use crate::models::{Customer, Order};

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((Wizard::new()
            .skippable_on(Operation::Edit)
            .start_on_step(2)
            .completed_icon(Icon::CircleCheck)
            .step(
                Step::new("Customer").schema((Select::relationship(
                    Order::customer_id,
                    Customer::name,
                )
                .label("Customer")
                .required(),)),
            )
            .step(
                Step::new("Review")
                    .schema((TextInput::new(Order::total).prefix("$").required(),)),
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
                        .label("Customer")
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
