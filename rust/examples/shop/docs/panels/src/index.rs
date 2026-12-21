//! The samples of docs/panels/index.md.

pub mod panel_declaration {
    //#region panels/index/1
    use halogen::form::FormDefaults;
    use halogen::{Colors, Icon, NavigationGroup, Panel};
    use halogen_react::React;

    use crate::admin::{dashboard, resources};
    use crate::models::User;
    use crate::policies::AdminPolicy;

    /// A group of the sidebar, which each resource joins by value.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::HasLabel)]
    pub enum Department {
        Sales,
        Catalog,
    }

    /// The shop's panel at `/admin`, where the team ships the orders and keeps the
    /// catalog.
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .brand_logo("/logo.svg")
            .dark_mode_brand_logo("/logo-dark.svg")
            .brand_logo_height("1.75rem")
            .favicon("/favicon.svg")
            .colors(Colors::new().primary("#3654d5"))
            .navigation_groups([
                NavigationGroup::new(Department::Sales).icon(Icon::ShoppingCart),
                NavigationGroup::new(Department::Catalog).icon(Icon::Store),
            ])
            // Orders are placed and shipped to the minute.
            .form_defaults(FormDefaults::new().without_seconds())
            .dashboard::<dashboard::ShopDashboard>()
            .resource::<resources::OrderResource>()
            .resource::<resources::CustomerResource>()
            .resource::<resources::ProductResource>()
            .resource::<resources::CategoryResource>()
    }
    //#endregion panels/index/1
}

pub mod register_middleware {
    //#region panels/index/middleware-2
    use halogen::Panel;
    use halogen_react::React;

    use crate::http::middleware::add_server_timing;
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .middleware(add_server_timing)
    }
    //#endregion panels/index/middleware-2
}

pub mod choose_boundary {
    //#region panels/index/middleware-3
    use halogen::Panel;
    use halogen_react::React;
    use laravel::http::middleware::CacheHeaders;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .middleware(CacheHeaders::new().private().no_cache())
            .auth_middleware(CacheHeaders::new().private().no_store())
    }
    //#endregion panels/index/middleware-3
}

pub mod build_links_destination_panel {
    //#region panels/index/multiple-panels-4
    use halogen::{Icon, NavigationItem, Panel, ResourcePage};
    use halogen_react::React;

    use crate::admin::Department;
    use crate::admin::resources::OrderResource;
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use crate::warehouse::Warehouse;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .navigation_item(
                NavigationItem::new("Packing table")
                    .url_with(|_user: &User| {
                        OrderResource::url_in::<Warehouse>(ResourcePage::Index)
                    })
                    .icon(Icon::Package)
                    .group(Department::Sales),
            )
    }
    //#endregion panels/index/multiple-panels-4
}

pub mod mount_panel_domain {
    use crate::models::User;
    use crate::policies::AdminPolicy as WarehousePolicy;
    use halogen::{Panel, PanelId};
    use halogen_react::React;
    pub struct Warehouse;
    impl PanelId for Warehouse {
        const ID: &'static str = "warehouse";
    }
    pub fn panel() -> Panel<User, Warehouse> {
        //#region panels/index/multiple-panels-5
        Panel::new(WarehousePolicy::view_panel)
            .renderer::<React>()
            .id::<Warehouse>()
            .domain("warehouse.example.com")
            .path("/")
            //#endregion panels/index/multiple-panels-5
            .renderer::<React>()
    }
}

pub mod configure_shared_page_per {
    use crate::models::User;
    use crate::policies::AdminPolicy as WarehousePolicy;
    use halogen::entries::TextEntry;
    use halogen::form::Form;
    use halogen::{Input, Panel, PanelId};
    use halogen_react::React;
    use serde::{Deserialize, Serialize};
    pub struct Warehouse;
    impl PanelId for Warehouse {
        const ID: &'static str = "warehouse";
    }
    #[derive(Input, Serialize, Deserialize)]
    pub struct ShippingRates {
        pub domestic: String,
    }
    #[halogen::page(policy = WarehousePolicy::view_panel)]
    impl halogen::Page for ShippingRatesPage {
        fn components(form: Form<ShippingRates>) -> Form<ShippingRates> {
            form.components((TextEntry::new(ShippingRates::domestic),))
        }
        async fn mount(_user: &User) -> laravel::Result<Option<ShippingRates>> {
            Ok(Some(ShippingRates {
                domestic: "$4.90".to_owned(),
            }))
        }
    }
    pub fn panel() -> Panel<User, Warehouse> {
        //#region panels/index/multiple-panels-7
        Panel::new(WarehousePolicy::view_panel)
            .renderer::<React>()
            .id::<Warehouse>()
            .page_with::<ShippingRatesPage>(|page| {
                page.slug("rates")
                    .navigation_label("Rates")
                    .without_navigation_group()
            })
            //#endregion panels/index/multiple-panels-7
            .renderer::<React>()
    }
}

pub mod use_active_panel_application {
    //#region panels/index/multiple-panels-8
    use halogen::{PanelId, is_panel};

    use crate::models::Order;

    /// The warehouse's panel.
    pub struct Warehouse;

    impl PanelId for Warehouse {
        const ID: &'static str = "warehouse";
    }

    /// The packer reads where the parcel goes; the office reads who it's for.
    pub fn shipped_message(order: &Order) -> String {
        let number = &order.number;
        if is_panel::<Warehouse>() {
            format!(
                "Order #{number} is on its way to {}.",
                order.shipping_country
            )
        } else {
            format!("Order #{number} shipped.")
        }
    }
    //#endregion panels/index/multiple-panels-8
}

pub mod choose_feedback_failed_status {
    //#region panels/index/errors-1
    use halogen::Panel;
    use halogen_react::React;
    use laravel::http::StatusCode;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .error_notification(
                StatusCode::PAYLOAD_TOO_LARGE,
                "Too large to save",
                "Each product photo must be under 8 MB. Resize it and try again.",
            )
    }
    //#endregion panels/index/errors-1
}

pub mod customize_failed_visits {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;
    pub fn panel() -> Panel<User> {
        //#region panels/index/errors-3
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .translations(
                "en",
                r#"{
                "errors.descriptions.forbidden": "Ask an admin for access to this page."
            }"#,
            )
        //#endregion panels/index/errors-3
    }
}
