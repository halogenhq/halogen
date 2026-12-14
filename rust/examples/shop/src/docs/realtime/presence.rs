//! The samples of docs/rust/realtime/presence.md.

pub mod see_who_has_record {
    //#region realtime/presence/1
    use halogen::{HasLabel, Panel};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .broadcasting()
            .user_name_with(|user: &User| {
                format!("{} ({})", user.name, user.role.label())
            })
    }
    //#endregion realtime/presence/1
}
