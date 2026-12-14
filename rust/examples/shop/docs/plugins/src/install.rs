//! The samples of docs/rust/plugins/install.md.

pub mod add_panel {
    //#region plugins/install/2
    use halogen::{Panel, RenderHook};
    use halogen_react::React;

    use crate::admin::plugins::StockAlerts;
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            // The admins read the low-stock count before the catalog's resources.
            .plugin_with(StockAlerts::default().render_hook(RenderHook::SidebarNavStart))
    }
    //#endregion plugins/install/2
}

pub mod configure_deployment {
    //#region plugins/install/5
    use laravel::Application;
    use laravel::foundation::ApplicationBuilder;

    use crate::admin::plugins::StockAlertsConfig;

    pub fn configure() -> ApplicationBuilder {
        Application::configure().with_config(|config, _env| {
            config.section_mut::<StockAlertsConfig>().threshold = 5;
        })
    }
    //#endregion plugins/install/5
}
