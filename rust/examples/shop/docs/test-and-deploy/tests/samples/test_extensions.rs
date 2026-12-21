//! Samples for docs/test-and-deploy/test-extensions.md.

mod assistant;
mod http_api;
mod mcp;

mod check_plugin {
    //#region test-and-deploy/test-extensions/1
    use app::admin::plugins::StockAlerts;
    use app::models::User;
    use halogen::testing::assert_plugin_conforms;
    use halogen_react::React;

    #[test]
    fn stock_alerts_conforms() {
        assert_plugin_conforms::<User, React>(StockAlerts::default());
    }
    //#endregion test-and-deploy/test-extensions/1
}

mod check_plugin_panel_own {
    mod maintenance_banner {
        use halogen::{Panel, PanelId, Plugin, schema};
        use laravel::auth::Authenticatable;
        use serde::Serialize;
        #[derive(Default)]
        pub struct MaintenanceBanner;
        impl<U: Authenticatable + Serialize, P: PanelId> Plugin<U, P> for MaintenanceBanner {
            const ID: &'static str = "maintenance-banner";
            const SCHEMA: u32 = schema::VERSION;
            type Config = ();
            fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
                panel
            }
        }
    }
    //#region test-and-deploy/test-extensions/2
    use app::models::User;
    use halogen::testing::assert_plugin_conforms_in;
    use halogen::{Panel, PanelId, any_user};
    use halogen_react::React;
    use maintenance_banner::MaintenanceBanner;

    /// The panel of the store's suppliers, beside the admin panel.
    struct Suppliers;

    impl PanelId for Suppliers {
        const ID: &'static str = "suppliers";
    }

    #[test]
    fn the_banner_conforms_in_the_suppliers_panel() {
        let panel = Panel::new(any_user::<User>)
            .id::<Suppliers>()
            .path("/suppliers")
            .plugin::<MaintenanceBanner>();
        assert_plugin_conforms_in::<MaintenanceBanner, React, _, _>(panel);
    }
    //#endregion test-and-deploy/test-extensions/2
}

mod check_custom_components_props {
    //#region test-and-deploy/test-extensions/4
    use app::models::User;
    use app::policies::AdminPolicy;
    use extending::custom_components::bind_field_column::ProductResource;
    use halogen::Panel;
    use halogen::testing::assert_custom_props;
    use halogen_react::React;

    /// The shop's panel with the product form whose stepper binds the stock.
    fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resource::<ProductResource>()
    }

    #[test]
    fn the_stock_stepper_receives_what_its_schema_describes() {
        let schema =
            std::fs::read_to_string("resources/js/halogen/stock-stepper.schema.json")
                .expect("the stepper's schema");
        assert_custom_props(&panel(), "StockStepper", &schema);
    }
    //#endregion test-and-deploy/test-extensions/4
}

mod check_record_store {
    //#region test-and-deploy/test-extensions/6
    use app::models::User;
    use halogen::testing::StoreFixtures;
    use serde::Serialize;

    #[derive(halogen::Row, Serialize, Clone)]
    pub struct RateCard {
        #[row(key)]
        pub service: String,
        pub zone: String,
    }

    pub fn fixtures(admin: &User) -> StoreFixtures<'_, User, RateCard> {
        StoreFixtures::new(admin, ["dhl-express", "ups-ground", "usps-priority"])
            .search("ground", ["ups-ground"])
            .sort(RateCard::zone)
            .outside("fedex-freight")
    }
    //#endregion test-and-deploy/test-extensions/6
}

mod check_renderer {
    //#region test-and-deploy/test-extensions/7
    use halogen_react::React;

    #[test]
    fn the_renderer_keeps_the_contract() {
        halogen::testing::assert_renderer_conforms::<React>();
    }
    //#endregion test-and-deploy/test-extensions/7
}
