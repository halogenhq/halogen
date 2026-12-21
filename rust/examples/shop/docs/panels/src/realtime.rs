//! The samples of docs/panels/realtime.md.

pub mod connected_pages {
    //#region panels/realtime/1
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .broadcasting()
    }
    //#endregion panels/realtime/1
}

pub mod turn_broadcasting {
    //#region panels/realtime/set-up-1
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .broadcasting()
    }
    //#endregion panels/realtime/set-up-1
}

pub mod send_notification_open_tabs {
    //#region panels/realtime/set-up-5
    use halogen::{Notification, Status};

    use crate::models::{Order, User};

    /// Tells the admin who took the order that it left the warehouse.
    pub async fn tell_shipped(order: &Order, admin: &User) -> laravel::Result<()> {
        Notification::new(format!("Order #{} shipped", order.number))
            .status(Status::Success)
            .broadcast(admin)
            .await
    }
    //#endregion panels/realtime/set-up-5
}

pub mod enable_broadcasting_panel {
    //#region panels/realtime/realtime-1
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .broadcasting()
    }
    //#endregion panels/realtime/realtime-1
}

pub mod refresh_list_once {
    //#region panels/realtime/live-data-1
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required().max_length(20),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table
                .columns((
                    TextColumn::new(Order::number).prefix("#").searchable(),
                    TextColumn::new(Order::status).badge(),
                ))
                // The team ships from this list together, and each sees the others' work
                // go.
                .auto_refresh()
        }
    }
    //#endregion panels/realtime/live-data-1
}

pub mod poll_data_changes_outside {
    //#region panels/realtime/live-data-5
    use std::time::Duration;

    use halogen::table::{Table, TextColumn};

    use crate::models::Product;

    fn table(table: Table<Product>) -> Table<Product> {
        table
            .columns((
                TextColumn::new(Product::name),
                TextColumn::new(Product::stock),
            ))
            .poll(Duration::from_secs(30))
            .polling_toggle()
    }
    //#endregion panels/realtime/live-data-5
}

pub mod follow_widgets_sources {
    //#region panels/realtime/live-data-6
    use halogen::widgets::Widgets;
    use halogen::{Dashboard, PanelPage};

    use crate::admin::widgets::{OrdersByStatus, RevenuePerWeek, ShopOverview};
    use crate::models::{Order, User};

    pub struct ShopDashboard;

    impl PanelPage for ShopDashboard {
        type User = User;
        const SLUG: &'static str = "";
    }

    impl Dashboard for ShopDashboard {
        type Filters = ();

        fn widgets(widgets: Widgets<User>) -> Widgets<User> {
            widgets
                .add_with::<ShopOverview>(|widget| widget.eager().live::<Order>())
                .add_with::<OrdersByStatus>(|widget| widget.live::<Order>())
                .add::<RevenuePerWeek>()
        }
    }
    //#endregion panels/realtime/live-data-6
}

pub mod keep_navigation_counts_current {
    //#region panels/realtime/live-data-7
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{Badge, Color};

    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        async fn navigation_badge(user: &User, _: &()) -> laravel::Result<Option<Badge>> {
            let pending = Self::scoped_query(user)?
                .filter(Order::status.eq(OrderStatus::Pending))
                .count()
                .await?;
            Ok((pending > 0).then(|| Badge::new(pending).color(Color::Warning)))
        }

        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required().max_length(20),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number),))
        }
    }
    //#endregion panels/realtime/live-data-7
}

pub mod see_who_has_record {
    //#region panels/realtime/presence-1
    use halogen::{HasLabel, Panel};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .broadcasting()
            .user_name_with(|user: &User| {
                format!("{} ({})", user.name, user.role.label())
            })
    }
    //#endregion panels/realtime/presence-1
}
