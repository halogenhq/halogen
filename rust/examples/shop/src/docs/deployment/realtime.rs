//! The samples of docs/rust/deployment/realtime.md.

pub mod enable_broadcasting_panel {
    //#region deployment/realtime/1
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .broadcasting()
    }
    //#endregion deployment/realtime/1
}
