//! The samples of docs/rust/panels/configuration.md.

pub mod registration {
    //#region panels/configuration/1
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel).renderer::<React>()
    }
    //#endregion panels/configuration/1
}

pub mod requests_writes {
    //#region panels/configuration/2
    use halogen::{Panel, RedirectPage};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .database_transactions()
            .resource_create_page_redirect(RedirectPage::Index)
            .resource_edit_page_redirect(RedirectPage::Index)
            .unsaved_changes_alerts()
    }
    //#endregion panels/configuration/2
}

pub mod files {
    //#region panels/configuration/3
    use halogen::Panel;
    use halogen_react::React;
    use laravel::time::ToSpan;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .max_pending_upload_bytes(64 * 1024 * 1024)
            .files_disk("local")
            .exports_retention(2.days())
    }
    //#endregion panels/configuration/3
}
