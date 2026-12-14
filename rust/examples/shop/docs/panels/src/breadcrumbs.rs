//! The samples of docs/rust/panels/breadcrumbs.md.

pub mod remove_trails_panel {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;
    pub fn panel() -> Panel<User> {
        //#region panels/breadcrumbs/1
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .without_breadcrumbs()
        //#endregion panels/breadcrumbs/1
    }
}
