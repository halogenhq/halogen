//! The samples of docs/rust/integrations/assistant.md.

pub mod turn_on {
    use halogen::Panel;
    use halogen::assistant::Assistant;

    use crate::models::{Conversation, User};

    //#region integrations/assistant/turn-on
    pub fn panel(panel: Panel<User>) -> Panel<User> {
        panel.conversations::<Conversation>().assistant(
            Assistant::new()
                .description("Ask about the orders, the customers and the catalog.")
                .suggestions(["Which orders wait to ship?", "Which products run low?"])
                .instructions(
                    "An order ships once it is paid. A product runs low under ten units \
                     in stock.",
                ),
        )
    }
    //#endregion integrations/assistant/turn-on
}

pub mod visible_for {
    use halogen::assistant::Assistant;

    use crate::models::User;

    //#region integrations/assistant/visible-for
    /// The admins ask the assistant, and the rest of the team works in the panel's pages.
    fn use_assistant(user: &User) -> bool {
        user.is_admin()
    }

    pub fn assistant() -> Assistant<User> {
        Assistant::new().visible_for(use_assistant)
    }
    //#endregion integrations/assistant/visible-for
}

pub mod limits {
    //#region integrations/assistant/limits
    use halogen::assistant::Assistant;
    use laravel::rate_limit::Limit;
    use laravel::time::ToSpan;

    use crate::models::User;

    pub fn assistant() -> Assistant<User> {
        Assistant::new()
            .rate_limit(Limit::per_minute(5))
            .daily_token_budget(200_000)
            .max_steps(6)
            .retention(30.days())
    }
    //#endregion integrations/assistant/limits
}
