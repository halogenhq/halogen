//! The samples of docs/forms/toggle.md.

pub mod usage {
    //#region forms/toggle/checkbox-1
    use halogen::form::{Checkbox, DateTimePicker, Form, Select, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::number)
                    .required()
                    .max_length(20)
                    .unique(),
                Select::relationship(Order::customer_id, Customer::name).required(),
                TextInput::new(Order::total)
                    .prefix("$")
                    .required()
                    .min_value(0.0),
                TextInput::new(Order::shipping_country)
                    .required()
                    .max_length(100),
                DateTimePicker::new(Order::placed_at).required(),
                Checkbox::new(Order::gift_wrap)
                    .helper_text("Ships without its prices on the packing slip."),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }
    //#endregion forms/toggle/checkbox-1

    pub fn form(form: halogen::form::Form<Order>) -> halogen::form::Form<Order> {
        <OrderResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod default {
    use crate::models::Order;
    use halogen::form::{Checkbox, Form};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/toggle/checkbox-3
            Checkbox::new(Order::gift_wrap).default(true),
            //#endregion forms/toggle/checkbox-3
        ))
    }
}

pub mod accepted {
    //#region forms/toggle/checkbox-4
    use halogen::form::Checkbox;
    use halogen::{Action, ActionDefinition, ActionResult, Input};
    use laravel::auth::Access;
    use serde::{Deserialize, Serialize};

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, OrderStatus, User};

    /// Cancels an open order, once the team has refunded its payment.
    #[derive(Action)]
    pub struct CancelOrder;

    #[derive(Input, Serialize, Deserialize)]
    pub struct CancelOrderInput {
        pub refunded: bool,
    }

    impl Action<OrderResource> for CancelOrder {
        type Input = CancelOrderInput;

        fn definition(
            definition: ActionDefinition<Order, CancelOrderInput>,
        ) -> ActionDefinition<Order, CancelOrderInput> {
            definition.schema((Checkbox::new(CancelOrderInput::refunded)
                .label("The customer's payment is refunded")
                .accepted(),))
        }

        async fn authorize(_user: &User, order: &Order) -> laravel::Result<Access> {
            Ok(if order.status.is_open() {
                Access::allow()
            } else {
                Access::deny("Only a pending or processing order is cancelled.")
            })
        }

        async fn handle(
            order: &mut Order,
            _user: &User,
            _input: CancelOrderInput,
        ) -> laravel::Result<ActionResult> {
            order.update().status(OrderStatus::Cancelled).await?;
            Ok(ActionResult::success(format!(
                "Order #{} cancelled.",
                order.number
            )))
        }
    }
    //#endregion forms/toggle/checkbox-4
}
