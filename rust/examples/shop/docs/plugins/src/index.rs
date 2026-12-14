//! The samples of docs/rust/plugins/index.md.

pub mod two_places_settings {
    //#region plugins/index/1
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
    //#endregion plugins/index/1
}
