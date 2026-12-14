//! The samples of docs/rust/actions/rate-limits.md.

pub mod limit_action {
    //#region actions/rate-limits/1
    use halogen::{Action, ActionDefinition, ActionResult, Icon, Notification, Status};
    use laravel::auth::Access;
    use laravel::mail::{self, Message};
    use laravel::rate_limit::Limit;

    use crate::admin::resources::OrderResource;
    use crate::models::{Customer, Order, User};

    #[derive(Action)]
    pub struct ResendConfirmation;

    impl Action<OrderResource> for ResendConfirmation {
        type Input = ();

        fn definition(
            definition: ActionDefinition<Order, ()>,
        ) -> ActionDefinition<Order, ()> {
            definition
                .label("Resend confirmation")
                .icon(Icon::MailCheck)
                .rate_limit(Limit::per_hour(3))
                .rate_limited_notification_with(|wait| {
                    Notification::new("Three confirmations an hour")
                        .body(format!(
                            "Resend this one in {} minutes.",
                            wait.as_millis().div_ceil(60_000)
                        ))
                        .status(Status::Warning)
                })
        }

        async fn authorize(_user: &User, _order: &Order) -> laravel::Result<Access> {
            Ok(Access::allow())
        }

        async fn handle(
            order: &mut Order,
            _user: &User,
            _input: (),
        ) -> laravel::Result<ActionResult> {
            let customer = Customer::query()
                .filter(Customer::id.eq(order.customer_id))
                .first()
                .await?;
            let Some(customer) = customer else {
                return Ok(ActionResult::danger(
                    "This order has no customer to write to.",
                ));
            };
            let message = Message::new()
                .subject(format!("Your order #{}", order.number))
                .text(format!(
                    "We have your order #{} for ${}.",
                    order.number, order.total
                ));
            mail::to(customer.email.as_str()).queue(message).await?;
            Ok(ActionResult::success(format!(
                "Confirmation sent to {}.",
                customer.email
            )))
        }
    }
    //#endregion actions/rate-limits/1
}
