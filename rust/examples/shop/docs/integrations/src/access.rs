//! The samples of docs/ai-and-api/access-tokens.md.

pub mod register_token_store {
    //#region integrations/access/1
    use halogen::Panel;
    use halogen::ai::Mcp;
    use halogen_react::React;
    use laravel::time::ToSpan;

    use crate::admin::resources::{OrderResource, ProductResource};
    use crate::models::{AccessToken, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .access_tokens::<AccessToken>()
            .resource::<OrderResource>()
            .resource::<ProductResource>()
            .mcp(
                Mcp::new()
                    .token_prefix("shop_")
                    .max_token_lifetime(30.days()),
            )
    }
    //#endregion integrations/access/1
}

pub mod choose_scopes {
    //#region integrations/access/3
    use halogen::ai::{Grant, Scope};

    pub fn read_orders() -> Grant {
        Grant::new([Scope::Read]).only(["orders", "products"])
    }
    //#endregion integrations/access/3
}

pub mod let_users_create_tokens {
    use crate::admin::pages::Profile;
    //#region integrations/access/4
    use halogen::form::AiAccess;
    use halogen::form::{Form, TextInput};

    fn components(form: Form<Profile>) -> Form<Profile> {
        form.components((
            TextInput::new(Profile::name).required().max_length(255),
            TextInput::new(Profile::email)
                .email()
                .required()
                .max_length(255),
            AiAccess::new(),
        ))
    }
    //#endregion integrations/access/4
}

pub mod revoke_token {
    //#region integrations/access/7
    use crate::models::User;

    pub struct UserPolicy;

    impl UserPolicy {
        /// Admins end any colleague's tokens, such as a forgotten one of someone who
        /// left.
        pub fn revoke_ai_access(user: &User, _member: &User) -> bool {
            user.is_admin()
        }
    }
    //#endregion integrations/access/7
}
