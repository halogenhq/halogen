//! The samples of docs/ai-and-api/assistant-screens.md.

pub mod assistant {
    use halogen::Panel;
    use halogen::assistant::Assistant;

    use crate::admin::widgets::RevenuePerWeek;
    use crate::models::{Conversation, Screen, User};

    //#region integrations/screens/assistant
    /// The admins share the screens that they save with the rest of the team.
    fn share_screens(user: &User) -> bool {
        user.is_admin()
    }

    pub fn panel(panel: Panel<User>) -> Panel<User> {
        panel
            .conversations::<Conversation>()
            .screens::<Screen>()
            .assistant(
                Assistant::new()
                    .share_screens_for(share_screens)
                    .widget::<RevenuePerWeek>(),
            )
    }
    //#endregion integrations/screens/assistant
}

pub mod widget_with {
    use halogen::assistant::Assistant;

    use crate::admin::widgets::RevenuePerWeek;
    use crate::models::User;
    use crate::policies::ReportPolicy;

    //#region integrations/screens/widget-with
    pub fn assistant() -> Assistant<User> {
        Assistant::new().widget_with::<RevenuePerWeek>(|widget| {
            widget.visible_for(ReportPolicy::view_revenue)
        })
    }
    //#endregion integrations/screens/widget-with
}
