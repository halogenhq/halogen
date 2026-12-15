//! The samples of docs/rust/realtime/discussions.md.

pub mod turn_discussions {
    //#region realtime/discussions/1
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::{DatabaseNotification, DiscussionMessage, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .database_notifications::<DatabaseNotification>()
            .discussions::<DiscussionMessage>()
            .broadcasting()
    }
    //#endregion realtime/discussions/1
}

pub mod give_resources_records_discussion {
    //#region realtime/discussions/3
    use halogen::form::{Form, TextInput, Textarea};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number,
        discussions
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::number)
                    .prefix("#")
                    .required()
                    .max_length(20),
                Textarea::new(Order::notes).rows(3),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).prefix("#").searchable(),))
        }
    }
    //#endregion realtime/discussions/3
}

pub mod give_page_discussion {
    //#region realtime/discussions/4
    use halogen::entries::TextEntry;
    use halogen::form::Form;
    use halogen::{Icon, Input};
    use serde::{Deserialize, Serialize};

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, OrderStatus, User};
    use crate::policies::AdminPolicy;

    /// What the shipping desk shows of the day's work.
    #[derive(Input, Serialize, Deserialize)]
    pub struct ShippingDesk {
        pub to_ship: u64,
    }

    #[halogen::page(
        slug = "shipping-desk",
        title = "Shipping desk",
        policy = AdminPolicy::view_panel,
        navigation_icon = Icon::Truck,
        discussions
    )]
    impl halogen::Page for ShippingDeskPage {
        fn components(form: Form<ShippingDesk>) -> Form<ShippingDesk> {
            form.components((
                TextEntry::new(ShippingDesk::to_ship).label("Orders to ship"),
            ))
        }

        async fn mount(user: &User) -> laravel::Result<Option<ShippingDesk>> {
            let to_ship = OrderResource::scoped_query(user)?
                .filter(Order::status.eq(OrderStatus::Processing))
                .count()
                .await?;
            Ok(Some(ShippingDesk { to_ship }))
        }

        async fn moderate_discussion(user: &User) -> laravel::Result<bool> {
            Ok(user.is_admin())
        }
    }
    //#endregion realtime/discussions/4
}

pub mod decide_who_reads_who {
    //#region realtime/discussions/5
    use laravel::auth::{Access, policy};

    use crate::models::{Order, User};

    pub struct OrderPolicy;

    #[policy]
    impl OrderPolicy {
        /// The team talks an open order over; a closed order's thread is read-only.
        pub fn discuss(_user: &User, order: &Order) -> Access {
            if order.status.is_open() {
                Access::allow()
            } else {
                Access::deny("A shipped or cancelled order's discussion is closed.")
            }
        }

        /// Admins tidy up any message.
        pub fn moderate_discussion(user: &User, _order: &Order) -> bool {
            user.is_admin()
        }
    }
    //#endregion realtime/discussions/5
}

pub mod mail_notifications_too {
    //#region realtime/discussions/6
    use halogen::{DiscussionReason, Panel};
    use halogen_react::React;

    use crate::models::{DatabaseNotification, DiscussionMessage, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .database_notifications::<DatabaseNotification>()
            .discussions::<DiscussionMessage>()
            .discussion_mail([DiscussionReason::Mention])
    }
    //#endregion realtime/discussions/6
}
