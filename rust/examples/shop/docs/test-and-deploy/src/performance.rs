//! Samples for docs/production/performance.md.

pub mod count_large_lists_limit {
    //#region test-and-deploy/performance/1
    use halogen::table::{SearchMode, SortDirection, Table, TextColumn};

    use crate::models::Order;

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((
                TextColumn::new(Order::number).searchable(),
                TextColumn::new(Order::placed_at).date_time().sortable(),
            ))
            .default_sort(Order::placed_at, SortDirection::Desc)
            .count_limit(10_000)
            .search_mode(SearchMode::Trigram)
    }
    //#endregion test-and-deploy/performance/1
}

pub mod load_widgets_page_cache {
    //#region test-and-deploy/performance/2
    use halogen::widgets::Widgets;
    use halogen::{Dashboard, PanelPage};
    use laravel::time::ToSpan;

    use crate::admin::widgets::{OrdersByStatus, RevenuePerWeek, ShopOverview};
    use crate::models::User;

    pub struct ShopDashboard;

    impl PanelPage for ShopDashboard {
        type User = User;
        const SLUG: &'static str = "";
    }

    impl Dashboard for ShopDashboard {
        type Filters = ();

        fn widgets(widgets: Widgets<User>) -> Widgets<User> {
            widgets
                .add_with::<ShopOverview>(|widget| widget.eager())
                .add_with::<RevenuePerWeek>(|widget| {
                    widget.cache(10.minutes(), 1.hours())
                })
                .add::<OrdersByStatus>()
        }
    }
    //#endregion test-and-deploy/performance/2
}

pub mod page_keyset {
    use crate::models::*;
    use halogen::table::*;
    fn table(table: Table<Order>) -> Table<Order> {
        //#region test-and-deploy/performance/large-tables-3
        table
            .cursor_paginate()
            .default_sort(Order::placed_at, SortDirection::Desc)
        //#endregion test-and-deploy/performance/large-tables-3
    }
}

pub mod show_list_records {
    //#region test-and-deploy/performance/large-tables-5
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, CustomerPolicy};

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((
                TextInput::new(Customer::name).required().max_length(255),
                TextInput::new(Customer::email).email().required().unique(),
                TextInput::new(Customer::country).required().max_length(100),
            ))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table
                .columns([TextColumn::new(Customer::email).searchable()])
                .count_limit(10_000)
                .lazy_loaded()
        }
    }
    //#endregion test-and-deploy/performance/large-tables-5
}

pub mod panel_on_the_server {
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region test-and-deploy/performance/server-rendering-panel
            .ssr()
        //#endregion test-and-deploy/performance/server-rendering-panel
    }
}

pub mod online_index {
    //#region test-and-deploy/performance/online-index
    use laravel::db::Connection;

    pub async fn migrate(db: &Connection) -> laravel::Result<()> {
        db.schema()
            .alter("orders", |table| {
                table.index(["user_id", "placed_at"]).online();
            })
            .await
    }
    //#endregion test-and-deploy/performance/online-index
}
