//! The samples of docs/rust/tutorial/dashboard.md.

pub mod overview_compares_two_periods_2 {
    //#region tutorial/dashboard/2
    use halogen::widgets::Widgets;
    use halogen::{Dashboard, PanelPage};

    use crate::admin::widgets::ShopOverview; // [!code ++]
    use crate::models::User;

    /// The panel's home page: how the shop did over the last month.
    pub struct ShopDashboard;

    impl PanelPage for ShopDashboard {
        type User = User;
        const SLUG: &'static str = "";
    }

    impl Dashboard for ShopDashboard {
        type Filters = ();

        fn widgets(widgets: Widgets<User>) -> Widgets<User> {
            widgets.add_with::<ShopOverview>(|widget| widget.eager()) // [!code ++]
        }
    }
    //#endregion tutorial/dashboard/2
}

pub mod revenue_appears_weekly_buckets_2 {
    //#region tutorial/dashboard/4
    use halogen::widgets::Widgets;
    use halogen::{Dashboard, PanelPage};

    use crate::admin::widgets::{RevenuePerWeek, ShopOverview};
    use crate::models::User;

    /// The panel's home page: how the shop did over the last month.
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
                .add::<RevenuePerWeek>() // [!code ++]
        }
    }
    //#endregion tutorial/dashboard/4
}
