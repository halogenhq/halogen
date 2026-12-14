//! The samples of docs/rust/panels/icons.md.

pub mod usage {
    //#region panels/icons/1
    use halogen::{Icon, IconAlias, NavigationGroup, Panel};
    use halogen_react::React;

    use crate::admin::Department;
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .navigation_groups([
                NavigationGroup::new(Department::Sales).icon(Icon::ShoppingCart),
                NavigationGroup::new(Department::Catalog).icon(Icon::Store),
            ])
            .icons([
                (IconAlias::DashboardNavigationItem, Icon::ChartNoAxesColumn),
                (IconAlias::TablesSearchField, Icon::TextSearch),
            ])
    }
    //#endregion panels/icons/1
}

pub mod custom_shapes {
    //#region panels/icons/2
    use halogen::{Icon, IconAlias, Panel};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    const SHOP_MARK: Icon = Icon::custom("shop-mark");

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .icons([(IconAlias::DashboardNavigationItem, SHOP_MARK)])
    }
    //#endregion panels/icons/2
}
