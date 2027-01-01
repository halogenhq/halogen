//! The samples of docs/plugins/build-a-plugin.md.

pub mod generate_plugin {
    //#region extending/build-a-plugin/2
    use halogen::{
        AssetModule, CustomElements, HookComponent, Panel, Plugin, RenderHook,
    };
    use laravel::config::Section;
    use laravel::embed::Embedded;
    use serde::Serialize;

    use crate::models::User;

    /// The settings of the Stock Alerts plugin: each field reads the environment variable
    /// that its `#[env(..)]` names, such as `#[env("STOCK_ALERTS_ENABLED", default =
    /// true)]`.
    #[derive(Clone, Section)]
    pub struct StockAlertsConfig {}

    /// The plugin's asset module and the files it imports, which the plugin embeds, so
    /// that the application needs no copy of them in `public`. The panel serves them at
    /// `/vendor/stock-alerts/`.
    const BUNDLE: Embedded = laravel::embed!("src/admin/plugins/stock_alerts/dist");

    #[derive(Default)]
    pub struct StockAlerts;

    impl Plugin<User> for StockAlerts {
        const ID: &'static str = "stock-alerts";
        // The schema version that the bundle in `dist` was built for, which its module
        // lists.
        const SCHEMA: u32 = 1;
        type Config = StockAlertsConfig;

        fn register(
            &self,
            panel: Panel<User>,
            _config: &StockAlertsConfig,
        ) -> Panel<User> {
            panel
                .render_hook::<StockAlertsNotice>(
                    RenderHook::SidebarNavEnd,
                    StockAlertsNoticeProps {},
                )
                .asset_module(
                    AssetModule::embedded(
                        CustomElements,
                        "stock-alerts",
                        BUNDLE,
                        "stock-alerts.js",
                    )
                    .components([StockAlertsNotice::COMPONENT])
                    .schema(1),
                )
        }
    }

    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct StockAlertsNoticeProps {}

    pub struct StockAlertsNotice;

    impl HookComponent for StockAlertsNotice {
        const COMPONENT: &'static str = "StockAlertsNotice";
        type Props = StockAlertsNoticeProps;
    }
    //#endregion extending/build-a-plugin/2
}

pub mod add_stock_alerts_download {
    //#region extending/build-a-plugin/3
    use halogen::{
        AnyPanel, AssetModule, CustomElements, HookComponent, HookPage, Panel, Plugin,
        RenderHook,
    };
    use laravel::auth::Authenticated;
    use laravel::config::Section;
    use laravel::db::Builder;
    use laravel::embed::Embedded;
    use laravel::http::{IntoResponse, Response, header};
    use serde::Serialize;

    use crate::models::{Product, ProductPolicy, ProductStatus, User};

    /// The settings of the Stock alerts plugin, which the deploy sets.
    #[derive(Clone, Section)]
    pub struct StockAlertsConfig {
        /// An active product with fewer units in stock than this runs low.
        #[env("STOCK_ALERTS_THRESHOLD", default = 10)]
        pub threshold: i32,
    }

    const BUNDLE: Embedded = laravel::embed!("src/admin/plugins/stock_alerts/dist");

    /// Counts the products that run low on stock, at the end of the sidebar unless the
    /// panel places it elsewhere, for those who reorder them.
    #[derive(Default)]
    pub struct StockAlerts {
        place: Option<RenderHook>,
    }

    impl StockAlerts {
        /// Shows the notice at `hook` rather than at the end of the sidebar's navigation.
        pub fn render_hook(mut self, hook: RenderHook) -> Self {
            self.place = Some(hook);
            self
        }
    }

    impl Plugin<User> for StockAlerts {
        const ID: &'static str = "stock-alerts";
        const SCHEMA: u32 = 1;
        type Config = StockAlertsConfig;

        fn register(
            &self,
            panel: Panel<User>,
            config: &StockAlertsConfig,
        ) -> Panel<User> {
            let threshold = config.threshold;
            let place = self.place.unwrap_or(RenderHook::SidebarNavEnd);
            panel
                .render_hook_with::<StockAlertsNotice>(place, |hook| {
                    hook.props_with(move |_admin: User, _page: HookPage| async move {
                        Ok(StockAlertsNoticeProps {
                            count: low_on_stock(threshold).count().await?,
                            threshold,
                            url: laravel::url::route(download, ())?,
                        })
                    })
                    .visible_for(ProductPolicy::create)
                })
                .authenticated_routes(|route| {
                    route.get("/stock-alerts/low-stock", download);
                })
                .asset_module(
                    AssetModule::embedded(
                        CustomElements,
                        "stock-alerts",
                        BUNDLE,
                        "stock-alerts.js",
                    )
                    .components([StockAlertsNotice::COMPONENT])
                    .stylesheets(["stock-alerts.css"])
                    .schema(1),
                )
        }

        /// Refuses to start with a threshold that no product could run below.
        async fn boot(
            &self,
            _panel: &AnyPanel<User>,
            config: &StockAlertsConfig,
        ) -> laravel::Result<()> {
            if config.threshold > 0 {
                Ok(())
            } else {
                Err(laravel::Error::msg(format!(
                    "STOCK_ALERTS_THRESHOLD is {}, but a product runs low below a number of \
                     units, such as 10",
                    config.threshold
                )))
            }
        }
    }

    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct StockAlertsNoticeProps {
        /// How many active products run low.
        pub count: u64,
        /// The number of units that they have fewer of.
        pub threshold: i32,
        /// Where their list downloads, as a CSV file.
        pub url: String,
    }

    pub struct StockAlertsNotice;

    impl HookComponent for StockAlertsNotice {
        const COMPONENT: &'static str = "StockAlertsNotice";
        type Props = StockAlertsNoticeProps;
    }

    /// `GET /admin/stock-alerts/low-stock`: the products that run low, fewest first, as
    /// CSV.
    async fn download(
        Authenticated(user): Authenticated<User>,
        config: Section<StockAlertsConfig>,
    ) -> laravel::Result<Response> {
        ProductPolicy::create(&user).authorize()?;
        let products = low_on_stock(config.threshold)
            .order_by(Product::stock.asc())
            .get()
            .await?;
        let mut csv = String::from("sku,name,stock\n");
        for product in products {
            let (sku, name) = (field(&product.sku), field(&product.name));
            csv.push_str(&format!("{sku},{name},{}\n", product.stock));
        }
        Ok((
            [
                (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
                (
                    header::CONTENT_DISPOSITION,
                    r#"attachment; filename="low-stock.csv""#,
                ),
            ],
            csv,
        )
            .into_response())
    }

    /// The active products with fewer than `threshold` units in stock.
    fn low_on_stock(threshold: i32) -> Builder<Product> {
        Product::query()
            .filter(Product::status.eq(ProductStatus::Active))
            .filter(Product::stock.lt(threshold))
    }

    /// A CSV field: quoted, with its quotes doubled, when it holds a comma, a quote or a
    /// line break.
    fn field(text: &str) -> String {
        if text.contains([',', '"', '\n', '\r']) {
            format!("\"{}\"", text.replace('"', "\"\""))
        } else {
            text.to_owned()
        }
    }
    //#endregion extending/build-a-plugin/3
}

pub mod let_each_panel_place {
    use halogen::{Panel, RenderHook};
    use halogen_react::React;

    use crate::admin::plugins::StockAlerts;
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region extending/build-a-plugin/4
            .plugin_with(StockAlerts::default().render_hook(RenderHook::SidebarNavStart))
        //#endregion extending/build-a-plugin/4
    }
}

pub mod trait_sample {
    //#region extending/build-a-plugin/reference-1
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
    //#endregion extending/build-a-plugin/reference-1
}

pub mod placement {
    //#region extending/build-a-plugin/placement
    use halogen::form::{Form, TextInput};
    use halogen::i18n::Label;
    use halogen::table::{Table, TextColumn};
    use halogen::{Cluster, NavigationItem, Panel, Placement, Plugin};

    use crate::models::{Tag, TagPolicy, User};

    #[halogen::resource(model = Tag, policy = TagPolicy, configuration = Placement)]
    impl halogen::ResourceHooks for TagResource {
        fn form(form: Form<Tag>) -> Form<Tag> {
            form.components((
                TextInput::new(Tag::name).required(),
                TextInput::new(Tag::slug).required(),
            ))
        }

        fn table(table: Table<Tag>) -> Table<Tag> {
            table.columns([TextColumn::new(Tag::name)])
        }
    }

    #[derive(Default)]
    pub struct TagManager {
        placement: Placement,
    }

    impl TagManager {
        pub fn cluster<C: Cluster>(mut self) -> Self {
            self.placement = self.placement.cluster::<C>();
            self
        }

        pub fn navigation_group(mut self, group: impl Into<Label>) -> Self {
            self.placement = self.placement.navigation_group(group);
            self
        }
    }

    impl Plugin<User> for TagManager {
        const ID: &'static str = "tag-manager";
        const SCHEMA: u32 = 1;
        type Config = ();

        fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
            let guide =
                NavigationItem::new("Tag guide").url("https://shop.example/tag-guide");
            panel
                .configured_resource(TagResource::with_configuration(
                    self.placement.clone(),
                ))
                .navigation_item(match self.placement.sidebar_group() {
                    Some(group) => guide.group(group),
                    None => guide,
                })
        }
    }
    //#endregion extending/build-a-plugin/placement
}

pub mod reading_plugin {
    //#region extending/build-a-plugin/reference-2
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
    //#endregion extending/build-a-plugin/reference-2
}

pub mod config {
    //#region extending/build-a-plugin/reference-4
    use laravel::config::Section;

    #[derive(Clone, Section)]
    pub struct StockAlertsConfig {
        #[env("STOCK_ALERTS_THRESHOLD", default = 10)]
        pub threshold: i32,
    }
    //#endregion extending/build-a-plugin/reference-4
}

#[allow(clippy::duplicate_mod)]
pub mod installation {
    // The crate's `database/migrations`, which the other plugin sample loads too.
    //#region extending/build-a-plugin/reference-5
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
    //#endregion extending/build-a-plugin/reference-5
}

pub mod pruning {
    //#region extending/build-a-plugin/on-prune
    use halogen::{Panel, Plugin};
    use laravel::db;
    use laravel::prelude::*;

    use crate::models::User;

    #[derive(Default)]
    pub struct StockAlerts;

    impl Plugin<User> for StockAlerts {
        const ID: &'static str = "stock-alerts";
        const SCHEMA: u32 = 1;
        type Config = ();

        fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
            panel.on_prune("stock alert emails", || async {
                db::table("stock_alert_emails")
                    .filter(db::col("sent_at").lt(laravel::now() - 30.days()))
                    .delete()
                    .await
            })
        }
    }
    //#endregion extending/build-a-plugin/on-prune
}

pub mod writing {
    //#region extending/build-a-plugin/write-records
    use serde_json::{Map, json};

    use crate::models::User;

    /// Archives a product that its supplier stopped making.
    pub async fn archive(user: &User, key: &str) -> laravel::Result<()> {
        let panel = halogen::panel::<User>().await?;
        let products = panel.records(user, "products").await?;
        let product = products.read(key).await?;
        let values = Map::from_iter([("status".to_owned(), json!("archived"))]);
        products.update(key, product.version, values).await?;
        Ok(())
    }
    //#endregion extending/build-a-plugin/write-records
}

pub mod calling {
    //#region extending/build-a-plugin/typed-address
    use halogen::public_network;
    use laravel::http::client;
    use serde_json::json;

    /// Tells the address in the settings that a product runs low.
    pub async fn notify(url: &str, sku: &str) -> laravel::Result<()> {
        public_network::check(url, &[])?;
        client::post(url)
            .configure_transport(public_network::transport(&[]))
            .json(json!({ "low_stock": sku }))
            .ensure_successful()
            .await?;
        Ok(())
    }
    //#endregion extending/build-a-plugin/typed-address
}

pub mod settings_add_up {
    //#region extending/build-a-plugin/reference-7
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
    //#endregion extending/build-a-plugin/reference-7
}

pub mod resources_with {
    //#region extending/build-a-plugin/resources-with
    use std::collections::BTreeMap;

    use halogen::json::Value;
    use halogen::{Panel, PanelColumn, Plugin};

    use crate::models::{Product, User};

    #[derive(Default)]
    pub struct StockAlerts;

    impl Plugin<User> for StockAlerts {
        const ID: &'static str = "stock-alerts";
        const SCHEMA: u32 = 1;
        type Config = ();

        fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
            panel.resources_with(|resource, additions| match resource.slug() {
                "products" => additions
                    .add_column(PanelColumn::new("sold_out", sold_out).label("Sold out")),
                _ => additions,
            })
        }
    }

    /// A mark for each listed product without a unit in stock, by the slug of its URL.
    async fn sold_out(
        _resource: &str,
        slugs: &[String],
        _user: Option<&User>,
    ) -> laravel::Result<BTreeMap<String, Value>> {
        let products = Product::query()
            .filter(Product::slug.is_in(slugs) & Product::stock.eq(0))
            .get()
            .await?;
        Ok(products
            .into_iter()
            .map(|product| (product.slug, Value::from("Sold out")))
            .collect())
    }
    //#endregion extending/build-a-plugin/resources-with
}

pub mod widgets {
    //#region extending/build-a-plugin/reference-9
    use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
    use halogen::{Panel, Plugin};

    use crate::models::{Product, User};

    /// The products without a unit in stock.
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
    //#endregion extending/build-a-plugin/reference-9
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
    //#region extending/build-a-plugin/reference-10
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
    //#endregion extending/build-a-plugin/reference-10
}

pub mod boot {
    use crate::admin::plugins::StockAlertsConfig;
    //#region extending/build-a-plugin/reference-12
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
    //#endregion extending/build-a-plugin/reference-12
}

pub mod routes {
    //#region extending/build-a-plugin/reference-14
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
    //#endregion extending/build-a-plugin/reference-14
}

pub mod plugin_any_panel {
    //#region extending/build-a-plugin/reference-15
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
    //#endregion extending/build-a-plugin/reference-15
}
