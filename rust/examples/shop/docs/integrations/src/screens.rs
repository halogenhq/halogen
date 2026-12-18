//! Samples of integrations/screens: the assistant's screens, which the team shares and which show
//! the host's widgets.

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
