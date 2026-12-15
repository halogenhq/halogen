//! The samples of docs/rust/notifications/toasts.md.

pub mod return_feedback_action {
    //#region notifications/toasts/1
    use halogen::{Action, ActionDefinition, ActionResult, Icon};
    use laravel::auth::Access;

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    #[derive(Action)]
    pub struct MarkAsShipped;

    impl Action<OrderResource> for MarkAsShipped {
        type Input = ();

        fn definition(
            definition: ActionDefinition<Order, ()>,
        ) -> ActionDefinition<Order, ()> {
            definition.icon(Icon::Truck)
        }

        async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
            Ok(OrderPolicy::ship(user, order))
        }

        async fn handle(
            order: &mut Order,
            _user: &User,
            _input: (),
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
    //#endregion notifications/toasts/1
}

pub mod send_feedback_hook_handler {
    //#region notifications/toasts/2
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{Notification, Status};

    use crate::models::{Product, ProductPolicy, ProductStatus, User};

    #[halogen::resource(model = Product, policy = ProductPolicy)]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name),))
        }
        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name),))
        }
        async fn after_save(
            product: &Product,
            _input: &(),
            _user: &User,
        ) -> laravel::Result<()> {
            if product.status == ProductStatus::Active && product.stock == 0 {
                Notification::new(format!("{} is out of stock", product.name))
                    .body("The store shows it as sold out until you restock it.")
                    .status(Status::Warning)
                    .send()?;
            }
            Ok(())
        }
    }
    //#endregion notifications/toasts/2
}

pub mod place_messages {
    //#region notifications/toasts/3
    use halogen::{NotificationsPosition, Panel};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .notifications_position(NotificationsPosition::TopCenter)
    }
    //#endregion notifications/toasts/3
}

pub mod word_failed_request_messages {
    //#region notifications/toasts/4
    use halogen::Panel;
    use halogen_react::React;
    use laravel::http::StatusCode;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .error_notification(
                StatusCode::PAYLOAD_TOO_LARGE,
                "Too large to save",
                "Attach product photos under 5 MB.",
            )
    }
    //#endregion notifications/toasts/4
}
