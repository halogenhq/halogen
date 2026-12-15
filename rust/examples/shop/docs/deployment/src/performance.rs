//! The samples of docs/rust/deployment/performance.md.

pub mod count_large_lists_limit {
    //#region deployment/performance/1
    use halogen::form::{Form, TextInput};
    use halogen::table::{SearchMode, SortDirection, Table, TextColumn};

    use crate::models::{Order, OrderPolicy};

    #[halogen::resource(model = Order, policy = OrderPolicy)]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required(),))
        }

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
    }
    //#endregion deployment/performance/1
}

pub mod load_widgets_page_cache {
    //#region deployment/performance/2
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
    //#endregion deployment/performance/2
}
