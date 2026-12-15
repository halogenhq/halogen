//! The samples of docs/rust/panels/multiple-panels.md.

pub mod build_links_destination_panel {
    //#region panels/multiple-panels/4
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
    //#endregion panels/multiple-panels/4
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
        //#region panels/multiple-panels/5
        Panel::new(WarehousePolicy::view_panel)
            .renderer::<React>()
            .id::<Warehouse>()
            .domain("warehouse.example.com")
            .path("/")
            //#endregion panels/multiple-panels/5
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
        //#region panels/multiple-panels/7
        Panel::new(WarehousePolicy::view_panel)
            .renderer::<React>()
            .id::<Warehouse>()
            .page_with::<ShippingRatesPage>(|page| {
                page.slug("rates")
                    .navigation_label("Rates")
                    .without_navigation_group()
            })
            //#endregion panels/multiple-panels/7
            .renderer::<React>()
    }
}

pub mod use_active_panel_application {
    //#region panels/multiple-panels/8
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
        match is_panel::<Warehouse>() {
            true => format!(
                "Order #{number} is on its way to {}.",
                order.shipping_country
            ),
            false => format!("Order #{number} shipped."),
        }
    }
    //#endregion panels/multiple-panels/8
}
