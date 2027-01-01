//! Samples for docs/production/personal-data.md.

pub mod set_periods {
    use halogen::Panel;
    use halogen_react::React;
    use laravel::time::ToSpan;

    use crate::models::{ActivityEntry, CollaborationDraft, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .broadcasting()
            //#region production/personal-data/periods
            .activity_log::<ActivityEntry>()
            .activity_log_retention(1.year())
            .collaboration_drafts::<CollaborationDraft>()
            .collaboration_draft_retention(7.days())
            .exports_retention(2.days())
        //#endregion production/personal-data/periods
    }
}

pub mod erase {
    use laravel::prelude::*;

    use crate::models::User;

    //#region production/personal-data/forget-user
    use halogen::accounts::forget_user;

    pub async fn erase(user: User) -> laravel::Result<()> {
        forget_user::<User>(user.id).await?;
        user.delete().await
    }
    //#endregion production/personal-data/forget-user
}
