//! The samples of docs/panels/notifications.md.

pub mod return_feedback_action {
    //#region panels/notifications/toasts-1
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
    //#endregion panels/notifications/toasts-1
}

pub mod send_feedback_hook_handler {
    //#region panels/notifications/toasts-2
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
    //#endregion panels/notifications/toasts-2
}

pub mod place_messages {
    use halogen::{NotificationsPosition, Panel};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/notifications/toasts-3
            .notifications_position(NotificationsPosition::TopCenter)
        //#endregion panels/notifications/toasts-3
    }
}

pub mod register_store_2 {
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::{DatabaseNotification, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/notifications/database-3
            .database_notifications::<DatabaseNotification>()
        //#endregion panels/notifications/database-3
    }
}

pub mod send_notification_user {
    //#region panels/notifications/database-4
    use halogen::{Icon, Notification, NotificationAction, ResourcePage, Status};

    use crate::admin::resources::ProductResource;
    use crate::models::{Product, User};

    /// Tells `admin` that `product` has five units or fewer left.
    pub async fn tell_low_stock(admin: &User, product: &Product) -> laravel::Result<()> {
        let url = ProductResource::url(ResourcePage::Edit(&product.slug))?;
        Notification::new(format!("{} is running low", product.name))
            .body(format!("{} left in stock.", product.stock))
            .status(Status::Warning)
            .icon(Icon::Package)
            .actions([NotificationAction::new("Restock").url(url).mark_as_read()])
            .send_to_database(admin)
            .await
    }
    //#endregion panels/notifications/database-4
}

pub mod send_notification_user_2 {
    //#region panels/notifications/database-5
    use halogen::{Icon, Notification, NotificationAction, Status};

    pub fn low_stock_notification() -> Notification {
        Notification::new("Pulse Sport Earbuds is running low")
            .body("5 left in stock.")
            .status(Status::Warning)
            .icon(Icon::Package)
            .actions([NotificationAction::new("Restock")
                .url("/admin/products/pulse-sport-earbuds/edit")
                .mark_as_read()])
    }
    //#endregion panels/notifications/database-5
}

pub mod read_refresh_messages {
    use std::time::Duration;

    use halogen::Panel;
    use halogen_react::React;

    use crate::models::{DatabaseNotification, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/notifications/database-10
            .database_notifications::<DatabaseNotification>()
            .database_notifications_polling_interval(Duration::from_secs(60))
        //#endregion panels/notifications/database-10
    }
}

pub mod place_bell {
    use halogen::{DatabaseNotificationsPosition, Panel};
    use halogen_react::React;

    use crate::models::{DatabaseNotification, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/notifications/database-11
            .database_notifications::<DatabaseNotification>()
            .database_notifications_position(DatabaseNotificationsPosition::Sidebar)
        //#endregion panels/notifications/database-11
    }
}

pub mod enable_reception_panel {
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::{DatabaseNotification, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/notifications/broadcast-1
            .database_notifications::<DatabaseNotification>()
            .broadcasting()
        //#endregion panels/notifications/broadcast-1
    }
}

pub mod send_durable_live_feedback {
    //#region panels/notifications/broadcast-2
    use halogen::{Icon, Notification, NotificationAction, ResourcePage, Status};

    use crate::admin::resources::ProductResource;
    use crate::models::{Product, User};

    /// Tells `admin` that `product` has five units or fewer left, at once and in their
    /// bell.
    pub async fn tell_low_stock(admin: &User, product: &Product) -> laravel::Result<()> {
        let url = ProductResource::url(ResourcePage::Edit(&product.slug))?;
        let low = Notification::new(format!("{} is running low", product.name))
            .body(format!("{} left in stock.", product.stock))
            .status(Status::Warning)
            .icon(Icon::Package)
            .actions([NotificationAction::new("Restock").url(url).mark_as_read()]);
        low.clone().send_to_database(admin).await?;
        low.broadcast(admin).await
    }
    //#endregion panels/notifications/broadcast-2
}

pub mod address_several_recipients {
    //#region panels/notifications/broadcast-4
    use halogen::{Notification, Status};

    use crate::models::{Product, Role, User};

    /// Tells every admin who has the panel open that `product` sold out.
    pub async fn announce_sold_out(product: &Product) -> laravel::Result<()> {
        let admins = User::query()
            .filter(User::role.eq(Role::Admin))
            .get()
            .await?;
        let sold_out = Notification::new(format!("{} sold out", product.name))
            .status(Status::Danger);
        for admin in &admins {
            sold_out.clone().broadcast(admin).await?;
        }
        Ok(())
    }
    //#endregion panels/notifications/broadcast-4
}

pub mod usage {
    //#region panels/notifications/reference-1
    use halogen::Notification;

    pub fn saved_notification() -> Notification {
        Notification::new("Saved.")
    }
    //#endregion panels/notifications/reference-1
}

pub mod status {
    //#region panels/notifications/reference-2
    use halogen::{Notification, Status};

    pub fn notification() -> Notification {
        Notification::new("Order #10263 shipped.").status(Status::Success)
    }
    //#endregion panels/notifications/reference-2
}

pub mod status_2 {
    //#region panels/notifications/reference-3
    use halogen::{Notification, Status};

    pub fn notification() -> Notification {
        Notification::new("Pulse Sport Earbuds is out of stock").status(Status::Warning)
    }
    //#endregion panels/notifications/reference-3
}

pub mod status_3 {
    //#region panels/notifications/reference-4
    use halogen::{Notification, Status};

    pub fn notification() -> Notification {
        Notification::new("Order #10263 could not be shipped").status(Status::Danger)
    }
    //#endregion panels/notifications/reference-4
}

pub mod body {
    //#region panels/notifications/reference-5
    use halogen::Notification;

    pub fn stock_notification() -> Notification {
        Notification::new("Stock received").body("Added 20 units of Pulse Sport Earbuds.")
    }
    //#endregion panels/notifications/reference-5
}

pub mod background {
    //#region panels/notifications/reference-6
    use halogen::{Color, Notification, Status};

    pub fn gift_notification() -> Notification {
        Notification::new("Gift order")
            .markdown_body("Order **#10263** asks for gift wrap.")
            .status(Status::Info)
            .color(Color::Info)
    }
    //#endregion panels/notifications/reference-6
}

pub mod icon_2 {
    //#region panels/notifications/reference-8
    use halogen::{Color, Icon, Notification};

    pub fn shipping_notification() -> Notification {
        Notification::new("Order #10263 shipped")
            .icon(Icon::Truck)
            .icon_color(Color::Primary)
    }
    //#endregion panels/notifications/reference-8
}

pub mod actions {
    //#region panels/notifications/reference-9
    use halogen::{Notification, NotificationAction, Status};

    pub fn order_notification() -> Notification {
        Notification::new("Order #10263 created")
            .status(Status::Success)
            .actions([
                NotificationAction::new("View order").url("/admin/orders/10263"),
                NotificationAction::new("Dismiss").button().close(),
            ])
    }
    //#endregion panels/notifications/reference-9
}

pub mod actions_2 {
    //#region panels/notifications/reference-10
    use halogen::{Notification, NotificationAction, Status};

    use crate::admin::actions::MarkAsShipped;
    use crate::admin::resources::OrderResource;
    use crate::models::Order;

    fn offer_shipping(order: &Order) -> laravel::Result<()> {
        Notification::new(format!("Order #{} created", order.number))
            .status(Status::Success)
            .actions([NotificationAction::new("Ship now")
                .button()
                .run::<OrderResource, MarkAsShipped>(&order.number)?
                .close()])
            .send()
    }
    //#endregion panels/notifications/reference-10
}

pub mod lifetime {
    //#region panels/notifications/reference-12
    use halogen::{Notification, NotificationAction, Status};

    pub fn price_list_notification() -> Notification {
        Notification::new("Price list ready")
            .status(Status::Success)
            .persistent()
            .actions([NotificationAction::new("Download").url("/admin/price-list.csv")])
    }
    //#endregion panels/notifications/reference-12
}

pub mod lifetime_2 {
    //#region panels/notifications/reference-13
    use std::time::Duration;

    use halogen::Notification;

    fn saved_notification() -> Notification {
        Notification::new("Saved.").duration(Duration::from_secs(10))
    }
    //#endregion panels/notifications/reference-13
}

pub mod queue_words_for_each {
    //#region panels/notifications/queue-to-database
    use halogen::{Notification, Status};

    use crate::models::{Product, Role, User};

    /// Tells every admin that `product` sold out.
    pub async fn tell_sold_out(product: &Product) -> laravel::Result<()> {
        let admins = User::query()
            .filter(User::role.eq(Role::Admin))
            .get()
            .await?;
        Notification::new(format!("{} sold out", product.name))
            .status(Status::Danger)
            .queue_to_database(admins.as_slice())
            .await
    }
    //#endregion panels/notifications/queue-to-database
}

pub mod stop_polling {
    use crate::models::{DatabaseNotification, User};
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/notifications/without-polling
            .database_notifications::<DatabaseNotification>()
            .without_database_notifications_polling()
        //#endregion panels/notifications/without-polling
    }
}

pub mod mark_from_action {
    use halogen::{Notification, NotificationAction};
    pub fn review_notification() -> Notification {
        //#region panels/notifications/mark-actions
        Notification::new("Order #10263 needs a second look").actions([
            NotificationAction::new("Open order")
                .url("/admin/orders/10263")
                .mark_as_read(),
            NotificationAction::new("Later").mark_as_unread().close(),
        ])
        //#endregion panels/notifications/mark-actions
    }
}

pub mod dress_actions {
    use halogen::{Color, Icon, Notification, NotificationAction};
    pub fn cancelled_notification() -> Notification {
        //#region panels/notifications/action-looks
        Notification::new("Order #10263 was cancelled").actions([
            NotificationAction::new("Refund")
                .url("/admin/orders/10263/edit")
                .button(),
            NotificationAction::new("Print")
                .url("/admin/orders/10263/print")
                .open_url_in_new_tab()
                .icon(Icon::Printer)
                .icon_button()
                .color(Color::Primary)
                .tooltip("Print the order"),
        ])
        //#endregion panels/notifications/action-looks
    }
}
