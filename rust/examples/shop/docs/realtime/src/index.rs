//! The samples of docs/rust/realtime/index.md.

pub mod connected_pages {
    //#region realtime/index/1
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .broadcasting()
    }
    //#endregion realtime/index/1
}
