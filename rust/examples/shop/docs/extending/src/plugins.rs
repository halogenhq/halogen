//! The samples of docs/plugins/index.md.

pub mod default_placement {
    use halogen::Panel;
    use halogen_react::React;

    use crate::admin::plugins::StockAlerts;
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region extending/plugins/1
            .plugin::<StockAlerts>()
        //#endregion extending/plugins/1
    }
}

pub mod add_panel {
    use halogen::{Panel, RenderHook};
    use halogen_react::React;

    use crate::admin::plugins::StockAlerts;
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region extending/plugins/install-2
            // The admins read the low-stock count before the catalog's resources.
            .plugin_with(StockAlerts::default().render_hook(RenderHook::SidebarNavStart))
        //#endregion extending/plugins/install-2
    }
}

pub mod configure_deployment {
    //#region extending/plugins/install-5
    use laravel::Application;
    use laravel::foundation::ApplicationBuilder;

    use crate::admin::plugins::StockAlertsConfig;

    pub fn configure() -> ApplicationBuilder {
        Application::configure().with_config(|config, _env| {
            config.section_mut::<StockAlertsConfig>().threshold = 5;
        })
    }
    //#endregion extending/plugins/install-5
}
