//! The samples of docs/forms/checkbox.md.

pub mod usage {
    //#region forms/toggle/checkbox-1
    use halogen::form::{Checkbox, Form};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components([Checkbox::new(Order::gift_wrap)
                .helper_text("Ships without its prices on the packing slip.")])
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number)])
        }
    }
    //#endregion forms/toggle/checkbox-1
}

pub mod default {
    use crate::models::Order;
    use halogen::form::{Checkbox, Form};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/toggle/checkbox-3
            Checkbox::new(Order::gift_wrap).default(true),
            //#endregion forms/toggle/checkbox-3
        ])
    }
}

pub mod default_with {
    use crate::models::{Order, User};
    use halogen::form::{Checkbox, Form};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/toggle/checkbox-default-with
            // The owner enters the gift orders that come by phone.
            Checkbox::new(Order::gift_wrap)
                .default_with(async |user: &User| Ok(user.is_admin())),
            //#endregion forms/toggle/checkbox-default-with
        ])
    }
}

pub mod accepted {
    use halogen::form::Checkbox;
    use halogen::{Action, ActionDefinition, ActionResult, Input};
    use laravel::auth::Access;
    use serde::{Deserialize, Serialize};

    use crate::models::{Order, OrderStatus, User};

    /// Cancels an open order, once the team has refunded its payment.
    #[derive(Action)]
    pub struct CancelOrder;

    #[derive(Input, Serialize, Deserialize)]
    pub struct CancelOrderInput {
        pub refunded: bool,
        pub dispatched: bool,
    }

    impl Action for CancelOrder {
        type Model = Order;
        type User = User;
        type Input = CancelOrderInput;

        fn definition(
            definition: ActionDefinition<Order, CancelOrderInput>,
        ) -> ActionDefinition<Order, CancelOrderInput> {
            definition.schema((
                //#region forms/toggle/checkbox-4
                Checkbox::new(CancelOrderInput::refunded)
                    .label("The customer's payment is refunded")
                    .accepted(),
                //#endregion forms/toggle/checkbox-4
                //#region forms/toggle/checkbox-declined
                Checkbox::new(CancelOrderInput::dispatched)
                    .label("The parcel has left the warehouse")
                    .declined(),
                //#endregion forms/toggle/checkbox-declined
            ))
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
}
