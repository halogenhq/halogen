//! The samples of docs/rust/actions/results.md.

pub mod write_toast_buttons {
    //#region actions/results/1
    use halogen::{
        Action, ActionDefinition, ActionResult, Notification, NotificationAction,
        ResourcePage,
    };
    use laravel::auth::Access;

    use crate::admin::resources::{CustomerResource, OrderResource};
    use crate::models::{Order, OrderStatus, User};

    #[derive(Action)]
    pub struct CancelOrder;
    impl Action<OrderResource> for CancelOrder {
        type Input = ();
        fn definition(
            definition: ActionDefinition<Order, ()>,
        ) -> ActionDefinition<Order, ()> {
            definition
        }
        async fn authorize(_user: &User, _order: &Order) -> laravel::Result<Access> {
            Ok(Access::allow())
        }
        async fn handle(
            order: &mut Order,
            _user: &User,
            _input: (),
        ) -> laravel::Result<ActionResult> {
            order.update().status(OrderStatus::Cancelled).await?;
            let customer = CustomerResource::url(ResourcePage::Edit(&order.customer_id))?;
            Ok(ActionResult::success(
                Notification::new(format!("Order #{} cancelled.", order.number))
                    .body("Let the customer know why.")
                    .persistent()
                    .actions([NotificationAction::new("Open customer").url(customer)]),
            ))
        }
    }
    //#endregion actions/results/1
}

pub mod run_action_toast {
    //#region actions/results/2
    use halogen::{Notification, NotificationAction, Status};

    use crate::admin::actions::MarkAsShipped;
    use crate::admin::resources::OrderResource;
    use crate::models::Order;

    fn payment_cleared(order: &Order) -> laravel::Result<()> {
        Notification::new(format!("Order #{} is paid", order.number))
            .status(Status::Success)
            .actions([NotificationAction::new("Mark as shipped")
                .button()
                .run::<OrderResource, MarkAsShipped>(&order.number)?
                .close()])
            .send()
    }
    //#endregion actions/results/2
}

pub mod hand_user_file {
    //#region actions/results/3
    use halogen::{Action, ActionDefinition, ActionResult, Icon};
    use laravel::auth::Access;
    use laravel::http::Download;

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, OrderItem, Product, User};

    #[derive(Action)]
    pub struct DownloadPackingSlip;

    impl Action<OrderResource> for DownloadPackingSlip {
        type Input = ();

        fn definition(
            definition: ActionDefinition<Order, ()>,
        ) -> ActionDefinition<Order, ()> {
            definition
                .label("Packing slip")
                .icon(Icon::Download)
                .downloads()
        }

        async fn authorize(_user: &User, _order: &Order) -> laravel::Result<Access> {
            Ok(Access::allow())
        }

        async fn handle(
            order: &mut Order,
            _user: &User,
            _input: (),
        ) -> laravel::Result<ActionResult> {
            let items = OrderItem::query()
                .filter(OrderItem::order_id.eq(order.id))
                .get()
                .await?;
            let mut slip = format!(
                "Order,{}\nShip to,{}\n\nQuantity,SKU\n",
                order.number, order.shipping_country
            );
            for item in items {
                let product = Product::query()
                    .filter(Product::id.eq(item.product_id))
                    .first()
                    .await?;
                let sku = product
                    .map(|product: Product| product.sku)
                    .unwrap_or_default();
                slip.push_str(&format!("{},{sku}\n", item.quantity));
            }
            let name = format!("packing-slip-{}.csv", order.number);
            Ok(ActionResult::download(Download::new(name, slip)))
        }
    }
    //#endregion actions/results/3
}

pub mod report_partial_work {
    //#region actions/results/4
    use halogen::ActionResult;
    use halogen::action::ActionStep;

    fn label_refused() -> ActionResult {
        ActionResult::partial(
            ["Charged the card"],
            [ActionStep::new("Printed the shipping label")
                .reason("The carrier's service is down")],
        )
    }
    //#endregion actions/results/4
}
