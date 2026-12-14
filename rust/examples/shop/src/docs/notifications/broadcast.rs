//! The samples of docs/rust/notifications/broadcast.md.

pub mod enable_reception_panel {
    //#region notifications/broadcast/1
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::{DatabaseNotification, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .database_notifications::<DatabaseNotification>()
            .broadcasting()
    }
    //#endregion notifications/broadcast/1
}

pub mod send_durable_live_feedback {
    //#region notifications/broadcast/2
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
    //#endregion notifications/broadcast/2
}

pub mod send_durable_live_feedback_2 {
    //#region notifications/broadcast/3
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
    //#endregion notifications/broadcast/3
}

pub mod address_several_recipients {
    //#region notifications/broadcast/4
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
    //#endregion notifications/broadcast/4
}

pub mod address_several_recipients_2 {
    //#region notifications/broadcast/5
    use halogen::{Notification, Status};

    pub fn sold_out_notification() -> Notification {
        Notification::new("Pulse Sport Earbuds sold out").status(Status::Danger)
    }
    //#endregion notifications/broadcast/5
}
