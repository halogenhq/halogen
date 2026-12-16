//! The samples of docs/rust/plugins/build.md.

pub mod generate_plugin {
    //#region plugins/build/2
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
    //#endregion plugins/build/2
}

pub mod add_stock_alerts_download {
    //#region plugins/build/3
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
    //#endregion plugins/build/3
}

pub mod let_each_panel_place {
    //#region plugins/build/4
    use halogen::{Panel, RenderHook};
    use halogen_react::React;

    use crate::admin::plugins::StockAlerts;
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .plugin_with(StockAlerts::default().render_hook(RenderHook::SidebarNavStart))
    }
    //#endregion plugins/build/4
}
