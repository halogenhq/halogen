//! The samples of docs/rust/deployment/server-rendering.md.

pub mod panel_on_the_server {
    //#region deployment/server-rendering/panel
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .ssr()
    }
    //#endregion deployment/server-rendering/panel
}
