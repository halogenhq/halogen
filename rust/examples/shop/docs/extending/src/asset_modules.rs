//! The samples of docs/customization/custom-components.md.

pub mod new {
    use halogen::{AssetModule, CustomElements, Panel};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region extending/asset-modules/1
            .asset_module(
                AssetModule::new(React, "/build/halogen-extensions/extensions.js")
                    .components(["StockStepper", "StockLevel", "StockLevelEntry"])
                    .pages(["Restock"]),
            )
            .asset_module(
                AssetModule::new(CustomElements, "/halogen/elements.js")
                    .components(["LoginHelp"]),
            )
        //#endregion extending/asset-modules/1
    }
}

pub mod stylesheet {
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region extending/asset-modules/stylesheet
            .stylesheet("/css/print.css")
        //#endregion extending/asset-modules/stylesheet
    }
}

pub mod embedded {
    //#region extending/asset-modules/2
    use halogen::{AssetModule, CustomElements};
    use laravel::embed::Embedded;

    const BUNDLE: Embedded = laravel::embed!("src/admin/plugins/stock_alerts/dist");

    pub fn module() -> AssetModule {
        AssetModule::embedded(CustomElements, "stock-alerts", BUNDLE, "stock-alerts.js")
            .components(["StockAlertsNotice"])
            .stylesheets(["stock-alerts.css"])
            .schema(1)
    }
    //#endregion extending/asset-modules/2
}

pub mod targets {
    //#region extending/asset-modules/5
    use halogen::{AssetModule, CustomElements, Panel, Plugin, RendererId};
    use laravel::embed::Embedded;

    use crate::models::User;

    const BUNDLE: Embedded = laravel::embed!("src/admin/plugins/stock_alerts/dist");

    /// The notice as a React component, which a React panel loads, named by the
    /// renderer's ID, so that the plugin doesn't depend on its crate.
    fn react() -> AssetModule {
        AssetModule::embedded(
            RendererId("react"),
            "stock-alerts",
            BUNDLE,
            "react/stock-alerts.js",
        )
        .components(["StockAlertsNotice"])
        .schema(1)
    }

    /// The notice as a custom element, which a panel of any other renderer loads.
    fn elements() -> AssetModule {
        AssetModule::embedded(CustomElements, "stock-alerts", BUNDLE, "stock-alerts.js")
            .components(["StockAlertsNotice"])
            .stylesheets(["stock-alerts.css"])
            .schema(1)
    }

    #[derive(Default)]
    pub struct StockAlerts;

    impl Plugin<User> for StockAlerts {
        const ID: &'static str = "stock-alerts";
        const SCHEMA: u32 = 1;
        type Config = ();

        fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
            panel.asset_module(react()).asset_module(elements())
        }
    }
    //#endregion extending/asset-modules/5
}
