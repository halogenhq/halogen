//! The samples of docs/rust/notifications/reference.md.

pub mod usage {
    //#region notifications/reference/1
    use halogen::Notification;

    pub fn saved_notification() -> Notification {
        Notification::new("Saved.")
    }
    //#endregion notifications/reference/1
}

pub mod status {
    //#region notifications/reference/2
    use halogen::{Notification, Status};

    pub fn notification() -> Notification {
        Notification::new("Order #10263 shipped.").status(Status::Success)
    }
    //#endregion notifications/reference/2
}

pub mod status_2 {
    //#region notifications/reference/3
    use halogen::{Notification, Status};

    pub fn notification() -> Notification {
        Notification::new("Pulse Sport Earbuds is out of stock").status(Status::Warning)
    }
    //#endregion notifications/reference/3
}

pub mod status_3 {
    //#region notifications/reference/4
    use halogen::{Notification, Status};

    pub fn notification() -> Notification {
        Notification::new("Order #10263 could not be shipped").status(Status::Danger)
    }
    //#endregion notifications/reference/4
}

pub mod body {
    //#region notifications/reference/5
    use halogen::Notification;

    pub fn stock_notification() -> Notification {
        Notification::new("Stock received").body("Added 20 units of Pulse Sport Earbuds.")
    }
    //#endregion notifications/reference/5
}

pub mod background {
    //#region notifications/reference/6
    use halogen::{Color, Notification, Status};

    pub fn gift_notification() -> Notification {
        Notification::new("Gift order")
            .markdown_body("Order **#10263** asks for gift wrap.")
            .status(Status::Info)
            .color(Color::Info)
    }
    //#endregion notifications/reference/6
}

pub mod icon {
    //#region notifications/reference/7
    use halogen::{Icon, Notification};

    pub fn shipping_notification() -> Notification {
        Notification::new("Order #10263 shipped").icon(Icon::Truck)
    }
    //#endregion notifications/reference/7
}

pub mod icon_2 {
    //#region notifications/reference/8
    use halogen::{Color, Icon, Notification};

    pub fn shipping_notification() -> Notification {
        Notification::new("Order #10263 shipped")
            .icon(Icon::Truck)
            .icon_color(Color::Primary)
    }
    //#endregion notifications/reference/8
}

pub mod actions {
    //#region notifications/reference/9
    use halogen::{Notification, NotificationAction, Status};

    pub fn order_notification() -> Notification {
        Notification::new("Order #10263 created")
            .status(Status::Success)
            .actions([
                NotificationAction::new("View order").url("/admin/orders/10263"),
                NotificationAction::new("Dismiss").button().close(),
            ])
    }
    //#endregion notifications/reference/9
}

pub mod actions_2 {
    //#region notifications/reference/10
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
    //#endregion notifications/reference/10
}

pub mod lifetime {
    //#region notifications/reference/12
    use halogen::{Notification, NotificationAction, Status};

    pub fn price_list_notification() -> Notification {
        Notification::new("Price list ready")
            .status(Status::Success)
            .persistent()
            .actions([NotificationAction::new("Download").url("/admin/price-list.csv")])
    }
    //#endregion notifications/reference/12
}

pub mod lifetime_2 {
    //#region notifications/reference/13
    use std::time::Duration;

    use halogen::Notification;

    fn saved_notification() -> Notification {
        Notification::new("Saved.").duration(Duration::from_secs(10))
    }
    //#endregion notifications/reference/13
}
