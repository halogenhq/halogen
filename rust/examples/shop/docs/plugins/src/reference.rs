//! The samples of docs/rust/plugins/reference.md.

pub mod trait_sample {
    //#region plugins/reference/1
    use halogen::i18n::Label;
    use halogen::{Icon, NavigationItem, Panel, Plugin};
    use halogen_react::React;
    use laravel::config::Section;

    use crate::admin::Department;
    use crate::models::User;
    use crate::policies::AdminPolicy;

    /// Where the shop's storefront lives, which the deploy sets.
    #[derive(Clone, Section)]
    pub struct CatalogLinksConfig {
        #[env("STOREFRONT_URL", default = "https://shop.example")]
        pub storefront: String,
    }

    /// Links the panel to the shop's storefront.
    #[derive(Default)]
    pub struct CatalogLinks {
        group: Option<Label>,
    }

    impl CatalogLinks {
        /// Files the Storefront link under the panel's sidebar `group`.
        pub fn navigation_group(mut self, group: impl Into<Label>) -> Self {
            self.group = Some(group.into());
            self
        }
    }

    impl Plugin<User> for CatalogLinks {
        const ID: &'static str = "catalog-links";
        const SCHEMA: u32 = 1;
        type Config = CatalogLinksConfig;

        fn register(
            &self,
            panel: Panel<User>,
            config: &CatalogLinksConfig,
        ) -> Panel<User> {
            let storefront = NavigationItem::new("Storefront")
                .url(config.storefront.clone())
                .icon(Icon::Store)
                .open_url_in_new_tab();
            panel.navigation_item(match self.group.clone() {
                Some(group) => storefront.group(group),
                None => storefront,
            })
        }
    }

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .plugin_with(CatalogLinks::default().navigation_group(Department::Catalog))
    }
    //#endregion plugins/reference/1
}

pub mod reading_plugin {
    //#region plugins/reference/2
    use halogen::i18n::Label;
    use halogen::{Panel, Plugin};

    use crate::models::User;

    #[derive(Default)]
    pub struct CatalogLinks {
        group: Option<Label>,
    }

    impl Plugin<User> for CatalogLinks {
        const ID: &'static str = "catalog-links";
        const SCHEMA: u32 = 1;
        type Config = ();

        fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
            panel.authenticated_routes(|route| {
                route.get("/catalog-links/group", group);
            })
        }
    }

    /// `GET /admin/catalog-links/group`: the sidebar group of this panel's Storefront
    /// link.
    async fn group() -> laravel::Result<String> {
        let links = halogen::plugin::<CatalogLinks>().await?;
        Ok(links.group.as_ref().map(Label::text).unwrap_or_default())
    }
    //#endregion plugins/reference/2
}

pub mod config {
    //#region plugins/reference/4
    use laravel::config::Section;

    #[derive(Clone, Section)]
    pub struct StockAlertsConfig {
        #[env("STOCK_ALERTS_THRESHOLD", default = 10)]
        pub threshold: i32,
    }
    //#endregion plugins/reference/4
}

#[allow(clippy::duplicate_mod)]
pub mod installation {
    // The crate's `database/migrations`, which the other plugin sample loads too.
    //#region plugins/reference/5
    use halogen::{Panel, PanelId, PanelUser, Plugin};
    use laravel::config::{Config, Env, Section};
    use laravel::container::Registrar;
    use laravel::foundation::{Providers, ServiceProvider};

    laravel::db::migrations!(fn migrations = "database/migrations");

    /// The banner's message, which the deploy sets.
    #[derive(Clone, Section)]
    pub struct MaintenanceBannerConfig {
        #[env("MAINTENANCE_BANNER_MESSAGE", default = "")]
        pub message: String,
    }

    /// What the crate registers in the application beyond its panels.
    pub struct MaintenanceBannerServiceProvider;

    impl ServiceProvider for MaintenanceBannerServiceProvider {
        fn config(&self, config: &mut Config, env: &Env) {
            config.discover(env!("CARGO_CRATE_NAME"), env);
        }

        fn register(&self, app: &mut Registrar) {
            app.migrations().add(migrations());
            app.discover(env!("CARGO_CRATE_NAME"));
        }
    }

    #[derive(Default)]
    pub struct MaintenanceBanner;

    impl<U: PanelUser, P: PanelId> Plugin<U, P> for MaintenanceBanner {
        const ID: &'static str = "maintenance-banner";
        const SCHEMA: u32 = 1;
        type Config = MaintenanceBannerConfig;

        fn providers(&self, providers: &mut Providers) {
            providers.add(MaintenanceBannerServiceProvider);
        }

        fn register(
            &self,
            panel: Panel<U, P>,
            _config: &MaintenanceBannerConfig,
        ) -> Panel<U, P> {
            panel
        }
    }
    //#endregion plugins/reference/5
}

pub mod settings_add_up {
    //#region plugins/reference/7
    use halogen::csp::Directive;
    use halogen::{Icon, NavigationGroup, NavigationItem, Panel, Plugin};

    use crate::admin::Department;
    use crate::models::User;

    /// Links the catalog to the supplier's, whose product photos the team pastes into
    /// descriptions.
    #[derive(Default)]
    pub struct SupplierCatalog;

    impl Plugin<User> for SupplierCatalog {
        const ID: &'static str = "supplier-catalog";
        const SCHEMA: u32 = 1;
        type Config = ();

        fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
            let catalog = NavigationGroup::new(Department::Catalog).icon(Icon::Package);
            panel
                .navigation_group(catalog)
                .navigation_item(
                    NavigationItem::new("Supplier catalog")
                        .url("https://supplier.example/catalog")
                        .icon(Icon::Truck)
                        .group(Department::Catalog)
                        .open_url_in_new_tab(),
                )
                .content_security_policy(
                    Directive::ImgSrc,
                    ["https://images.supplier.example"],
                )
        }
    }
    //#endregion plugins/reference/7
}

pub mod widgets {
    //#region plugins/reference/9
    use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
    use halogen::{Panel, Plugin};

    use crate::models::{Product, ProductStatus, User};

    /// The active products that sold out.
    #[derive(Widget)]
    pub struct OutOfStock;

    impl Widget for OutOfStock {
        type User = User;
        type Filters = ();
        type Content = StatsOverviewWidget;

        async fn content(
            context: &Context<'_, Self>,
        ) -> laravel::Result<StatsOverviewWidget> {
            let sold_out = context
                .scope::<Product>(Product::query())
                .filter(Product::status.eq(ProductStatus::Active))
                .filter(Product::stock.eq(0));
            Ok(StatsOverviewWidget::new([Stat::of(sold_out)
                .label("Out of stock")
                .count()
                .await?]))
        }
    }

    #[derive(Default)]
    pub struct StockAlerts;

    impl Plugin<User> for StockAlerts {
        const ID: &'static str = "stock-alerts";
        const SCHEMA: u32 = 1;
        type Config = ();

        fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
            panel.widget::<OutOfStock>()
        }
    }
    //#endregion plugins/reference/9
}

pub mod widgets_2 {
    use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
    #[derive(Widget)]
    pub struct OutOfStock;
    impl Widget for OutOfStock {
        type User = User;
        type Filters = ();
        type Content = StatsOverviewWidget;
        async fn content(
            _context: &Context<'_, Self>,
        ) -> laravel::Result<StatsOverviewWidget> {
            Ok(StatsOverviewWidget::new([Stat::new("Out of stock", 0)]))
        }
    }
    //#region plugins/reference/10
    use halogen::widgets::Widgets;
    use halogen::{Dashboard, PanelPage};

    use crate::admin::widgets::{OrdersByStatus, RevenuePerWeek, ShopOverview};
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
                .add::<RevenuePerWeek>()
                .add::<OrdersByStatus>()
                .without::<OutOfStock>()
        }
    }
    //#endregion plugins/reference/10
}

pub mod boot {
    use crate::admin::plugins::StockAlertsConfig;
    //#region plugins/reference/12
    use halogen::{AnyPanel, Panel, Plugin};

    use crate::models::User;

    #[derive(Default)]
    pub struct StockAlerts;

    impl Plugin<User> for StockAlerts {
        const ID: &'static str = "stock-alerts";
        const SCHEMA: u32 = 1;
        type Config = StockAlertsConfig;

        fn register(
            &self,
            panel: Panel<User>,
            _config: &StockAlertsConfig,
        ) -> Panel<User> {
            panel
        }

        async fn boot(
            &self,
            panel: &AnyPanel<User>,
            config: &StockAlertsConfig,
        ) -> laravel::Result<()> {
            if panel.has_tenancy() {
                return Err(laravel::Error::msg(format!(
                    "the panel `{}` has tenants, and Stock alerts counts every store's products",
                    panel.id()
                )));
            }
            if config.threshold > 0 {
                Ok(())
            } else {
                Err(laravel::Error::msg(
                    "STOCK_ALERTS_THRESHOLD is under 1 unit",
                ))
            }
        }
    }
    //#endregion plugins/reference/12
}

pub mod routes {
    //#region plugins/reference/14
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    async fn status() -> &'static str {
        "ok"
    }

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .routes(|route| {
                route.get("/stock-alerts/status", status);
            })
    }
    //#endregion plugins/reference/14
}

pub mod plugin_any_panel {
    //#region plugins/reference/15
    use halogen::{Icon, NavigationItem, Panel, PanelId, PanelUser, Plugin};

    /// Links each panel that installs it to the shop's status page.
    #[derive(Default)]
    pub struct StatusLink;

    impl<U: PanelUser, P: PanelId> Plugin<U, P> for StatusLink {
        const ID: &'static str = "status-link";
        const SCHEMA: u32 = 1;
        type Config = ();

        fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
            panel.navigation_item(
                NavigationItem::new("Status")
                    .url("https://status.shop.example")
                    .icon(Icon::Activity)
                    .open_url_in_new_tab(),
            )
        }
    }
    //#endregion plugins/reference/15
}
