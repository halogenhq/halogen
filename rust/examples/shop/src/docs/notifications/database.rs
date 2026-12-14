//! The samples of docs/rust/notifications/database.md.

pub mod register_store_2 {
    //#region notifications/database/3
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::{DatabaseNotification, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .database_notifications::<DatabaseNotification>()
    }
    //#endregion notifications/database/3
}

pub mod send_notification_user {
    //#region notifications/database/4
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
    //#endregion notifications/database/4
}

pub mod send_notification_user_2 {
    //#region notifications/database/5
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
    //#endregion notifications/database/5
}

pub mod queue_delivery_several_users {
    //#region notifications/database/6
    use halogen::{Notification, Status};
    use laravel::notification;

    use crate::models::{Product, Role, User};

    /// Tells every admin that `product` sold out.
    pub async fn tell_sold_out(product: &Product) -> laravel::Result<()> {
        let admins = User::query()
            .filter(User::role.eq(Role::Admin))
            .get()
            .await?;
        let sold_out = Notification::new(format!("{} sold out", product.name))
            .status(Status::Danger);
        notification::to(admins.as_slice()).queue(sold_out).await?;
        Ok(())
    }
    //#endregion notifications/database/6
}

pub mod queue_delivery_several_users_2 {
    //#region notifications/database/7
    use halogen::{Notification, Status};

    pub fn sold_out_notification() -> Notification {
        Notification::new("Pulse Sport Earbuds sold out").status(Status::Danger)
    }
    //#endregion notifications/database/7
}

pub mod queue_delivery_several_users_4 {
    //#region notifications/database/9
    use halogen::{Notification, Status};

    pub fn cancelled_notification() -> Notification {
        Notification::new("Order #10263 was cancelled").status(Status::Danger)
    }
    //#endregion notifications/database/9
}

pub mod read_refresh_messages {
    //#region notifications/database/10
    use std::time::Duration;

    use halogen::Panel;
    use halogen_react::React;

    use crate::models::{DatabaseNotification, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .database_notifications::<DatabaseNotification>()
            .database_notifications_polling_interval(Duration::from_secs(60))
    }
    //#endregion notifications/database/10
}

pub mod place_bell {
    //#region notifications/database/11
    use halogen::{DatabaseNotificationsPosition, Panel};
    use halogen_react::React;

    use crate::models::{DatabaseNotification, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .database_notifications::<DatabaseNotification>()
            .database_notifications_position(DatabaseNotificationsPosition::Sidebar)
    }
    //#endregion notifications/database/11
}
