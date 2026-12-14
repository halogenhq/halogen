//! The samples of docs/rust/users-and-access/index.md.

pub mod configure_account_area {
    //#region users-and-access/index/1
    use halogen::Panel;
    use halogen_react::React;

    use crate::admin::pages::ProfilePage;
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .password_reset()
            .profile::<ProfilePage>()
    }
    //#endregion users-and-access/index/1
}
