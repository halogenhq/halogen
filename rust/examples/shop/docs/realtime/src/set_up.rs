//! The samples of docs/rust/realtime/set-up.md.

pub mod turn_broadcasting {
    //#region realtime/set-up/1
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .broadcasting()
    }
    //#endregion realtime/set-up/1
}

pub mod send_notification_open_tabs {
    //#region realtime/set-up/5
    use halogen::{Notification, Status};

    use crate::models::{Order, User};

    /// Tells the admin who took the order that it left the warehouse.
    pub async fn tell_shipped(order: &Order, admin: &User) -> laravel::Result<()> {
        Notification::new(format!("Order #{} shipped", order.number))
            .status(Status::Success)
            .broadcast(admin)
            .await
    }
    //#endregion realtime/set-up/5
}
