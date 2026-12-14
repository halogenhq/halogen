//! The samples of docs/rust/resources/linking.md.

pub mod link_record_pages {
    //#region resources/linking/1
    use halogen::{Icon, Notification, NotificationAction, ResourcePage, Status};

    use crate::admin::resources::OrderResource;
    use crate::models::Order;

    /// `notification` about `order`, with a link to the order.
    pub fn about_order(
        notification: Notification,
        order: &Order,
    ) -> laravel::Result<Notification> {
        let url = OrderResource::url(ResourcePage::Edit(&order.number))?;
        Ok(notification
            .body(format!("Order #{}", order.number))
            .status(Status::Info)
            .icon(Icon::ShoppingCart)
            .actions([NotificationAction::new("Open the order")
                .url(url)
                .mark_as_read()]))
    }
    //#endregion resources/linking/1
}

pub mod retain_panel_tenant_context {
    //#region resources/linking/3
    use halogen::ResourcePage;

    use crate::admin::resources::OrderResource;
    use crate::models::Order;

    /// The order in the warehouse's panel, whose ID type is `Warehouse`.
    pub fn in_the_warehouse(order: &Order) -> laravel::Result<String> {
        OrderResource::url_in::<Warehouse>(ResourcePage::Edit(&order.number))
    }
    //#endregion resources/linking/3
    #[derive(Debug, Default)]
    pub struct Warehouse;
    impl halogen::PanelId for Warehouse {
        const ID: &'static str = "warehouse";
    }
}

pub mod open_action_modal {
    //#region resources/linking/4
    use crate::admin::actions::MarkAsShipped;
    use crate::admin::resources::OrderResource;
    use crate::models::Order;

    /// The link that ships `order` from its row of the orders list.
    pub fn ship_link(order: &Order) -> laravel::Result<String> {
        OrderResource::action_url::<MarkAsShipped>(&order.number)
    }
    //#endregion resources/linking/4
}

pub mod prefill_creation {
    //#region resources/linking/5
    use crate::admin::resources::OrderResource;
    use crate::models::{Customer, Order};

    /// The order form, with `customer` chosen.
    pub fn new_order_for(customer: &Customer) -> laravel::Result<String> {
        OrderResource::create_url_with(|data| {
            data.insert(Order::customer_id, customer.id)
        })
    }
    //#endregion resources/linking/5
}
