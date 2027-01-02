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
    use halogen::Panel;
    use halogen_react::React;

    use crate::http::middleware::add_server_timing;
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/index/middleware-2
            .middleware(add_server_timing)
        //#endregion panels/index/middleware-2
    }
}

pub mod choose_boundary {
    use halogen::Panel;
    use halogen_react::React;
    use laravel::http::middleware::CacheHeaders;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/index/middleware-3
            .middleware(CacheHeaders::new().private().no_cache())
            .auth_middleware(CacheHeaders::new().private().no_store())
        //#endregion panels/index/middleware-3
    }
}

pub mod build_links_destination_panel {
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
            //#region panels/index/multiple-panels-4
            .navigation_item(
                NavigationItem::new("Packing table")
                    .url_with(|_user: &User| {
                        OrderResource::url_in::<Warehouse>(ResourcePage::Index)
                    })
                    .icon(Icon::Package)
                    .group(Department::Sales),
            )
        //#endregion panels/index/multiple-panels-4
    }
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
        Panel::new(WarehousePolicy::view_panel)
            .renderer::<React>()
            //#region panels/index/multiple-panels-5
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
            form.components([TextEntry::new(ShippingRates::domestic)])
        }
        async fn mount(_user: &User) -> laravel::Result<Option<ShippingRates>> {
            Ok(Some(ShippingRates {
                domestic: "$4.90".to_owned(),
            }))
        }
    }
    pub fn panel() -> Panel<User, Warehouse> {
        Panel::new(WarehousePolicy::view_panel)
            .renderer::<React>()
            //#region panels/index/multiple-panels-7
            .id::<Warehouse>()
            .path("/warehouse")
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
    use halogen::is_panel;

    use crate::models::Order;
    use crate::warehouse::Warehouse;

    /// The packer reads where the parcel goes, and the office reads its number.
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
    use halogen::Panel;
    use halogen_react::React;
    use laravel::http::StatusCode;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/index/errors-1
            .error_notification(
                StatusCode::PAYLOAD_TOO_LARGE,
                "Too large to save",
                "Each product photo must be under 8 MB. Resize it and try again.",
            )
        //#endregion panels/index/errors-1
    }
}

pub mod customize_failed_visits {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/index/errors-3
            .translations(
                "en",
                r#"{
                "errors.descriptions.forbidden": "Ask an admin for access to this page."
            }"#,
            )
        //#endregion panels/index/errors-3
    }
}

pub mod option_register {
    use crate::admin::dashboard::ShopDashboard;
    use crate::admin::resources::OrderResource;
    use crate::models::User;
    use crate::pages::write_settings_page::SettingsPage;
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/index/register
            .dashboard::<ShopDashboard>()
            .resource::<OrderResource>()
            .page::<SettingsPage>()
        //#endregion panels/index/register
    }
}

pub mod option_path {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/index/path
            .path("/staff")
        //#endregion panels/index/path
    }
}

pub mod option_home_url {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/index/home-url
            .home_url("https://shop.example.com")
        //#endregion panels/index/home-url
    }
}

pub mod option_on_boot {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/index/on-boot
            .on_boot(|panel| {
                Box::pin(async move {
                    println!("The panel is ready at {}", panel.path());
                    Ok(())
                })
            })
        //#endregion panels/index/on-boot
    }
}

pub mod option_without_error_notifications {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/index/without-error-notifications
            .without_error_notifications()
        //#endregion panels/index/without-error-notifications
    }
}

pub mod add_authenticated_route {
    //#region panels/index/authenticated-routes
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::{Order, OrderStatus, User};
    use crate::policies::AdminPolicy;

    /// `GET /admin/pending-orders`: how many orders wait for their payment.
    async fn pending_orders() -> laravel::Result<String> {
        let pending = Order::query()
            .filter(Order::status.eq(OrderStatus::Pending))
            .count()
            .await?;
        Ok(pending.to_string())
    }

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .authenticated_routes(|route| {
                route.get("/pending-orders", pending_orders);
            })
    }
    //#endregion panels/index/authenticated-routes
}

pub mod write_session {
    //#region panels/index/session-read-only
    use halogen::is_session_read_only;
    use laravel::http::{Next, Request, Response, middleware};

    #[middleware]
    pub async fn remember_last_page(
        request: Request,
        next: Next,
    ) -> laravel::Result<Response> {
        if !is_session_read_only(&request) {
            request.session()?.put("last_page", request.full_url());
        }
        Ok(next.run(request).await)
    }
    //#endregion panels/index/session-read-only
}

pub mod keep_for_the_request {
    //#region panels/index/hidden-context
    use laravel::context;
    use laravel::http::{Next, Request, Response, middleware};

    /// Each packing table ships to one country, which its browser's session holds.
    #[middleware]
    pub async fn set_packing_country(
        request: Request,
        next: Next,
    ) -> laravel::Result<Response> {
        if let Some(country) = request.session()?.get::<String>("packing_country") {
            context::add_hidden("packing_country", country);
        }
        Ok(next.run(request).await)
    }
    //#endregion panels/index/hidden-context
}

pub mod read_for_the_request {
    use halogen::Badge;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use laravel::context;

    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    #[halogen::resource(model = Order, policy = OrderPolicy)]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components([TextInput::new(Order::number).required()])
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number)])
        }

        //#region panels/index/hidden-context-badge
        async fn navigation_badge(user: &User, _: &()) -> laravel::Result<Option<Badge>> {
            let Some(country) = context::get_hidden::<String>("packing_country") else {
                return Ok(None);
            };
            let to_pack = OrderResource::scoped_query(user)?
                .filter(Order::status.eq(OrderStatus::Processing))
                .filter(Order::shipping_country.eq(country))
                .count()
                .await?;
            Ok(Some(Badge::new(to_pack)))
        }
        //#endregion panels/index/hidden-context-badge
    }
}
