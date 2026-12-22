//! The samples of docs/actions/queued-actions.md.

pub mod queue_action {
    //#region actions/queued-actions/1
    use halogen::{Action, ActionDefinition, BulkAction, Icon};
    use laravel::auth::Access;

    use crate::admin::resources::ProductResource;
    use crate::models::{Product, ProductPolicy, ProductStatus, User};

    /// Takes the selected products off the store, a chunk of them at a time on the queue.
    #[derive(Action)]
    pub struct ArchiveSelected;

    impl BulkAction<ProductResource> for ArchiveSelected {
        type Input = ();

        fn definition(
            definition: ActionDefinition<Product>,
        ) -> ActionDefinition<Product> {
            definition
                .label("Archive")
                .icon(Icon::Archive)
                .requires_confirmation()
                .visible_with(|product: &Product| {
                    product.status != ProductStatus::Archived
                })
                .queued()
        }

        async fn authorize(user: &User, product: &Product) -> laravel::Result<Access> {
            Ok(ProductPolicy::update(user, product))
        }

        async fn handle(
            product: &mut Product,
            _user: &User,
            _input: &(),
        ) -> laravel::Result<()> {
            product.update().status(ProductStatus::Archived).await
        }
    }
    //#endregion actions/queued-actions/1
}

pub mod choose_queue {
    //#region actions/queued-actions/queue
    use halogen::ActionDefinition;
    use laravel::time::ToSpan;

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .queue("backups")
            .timeout(6.hours())
            .without_overlapping()
    }
    //#endregion actions/queued-actions/queue
}

pub mod limit_action {
    //#region actions/queued-actions/rate-limits-1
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
                    too_soon(wait.as_millis().div_ceil(60_000))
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

    pub fn too_soon(minutes: impl std::fmt::Display) -> Notification {
        Notification::new("Three confirmations an hour")
            .body(format!("Resend this one in {minutes} minutes."))
            .status(Status::Warning)
    }
    //#endregion actions/queued-actions/rate-limits-1
}
