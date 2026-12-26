//! The samples of docs/ai-and-api/access-tokens.md.

pub mod register_token_store {
    //#region integrations/access/1
    use halogen::Panel;
    use halogen::ai::Mcp;
    use laravel::time::ToSpan;

    use crate::models::{AccessToken, User};

    pub fn panel(panel: Panel<User>) -> Panel<User> {
        panel.access_tokens::<AccessToken>().mcp(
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

pub mod mix_scopes {
    //#region integrations/access/mixed-scopes
    use halogen::ai::{Grant, ResourceScope, Scope};

    pub fn warehouse_grant() -> Grant {
        Grant::from_iter([
            ResourceScope::every(Scope::Read),
            ResourceScope::on(Scope::Write, "orders"),
        ])
    }
    //#endregion integrations/access/mixed-scopes
}

pub mod limit_tenants {
    //#region integrations/access/only-tenants
    use halogen::ai::{Grant, Scope};

    use crate::models::Store;

    pub fn read_orders_of(store: &Store) -> laravel::Result<Grant> {
        Grant::new([Scope::Read])
            .only(["orders"])
            .only_tenants([store])
    }
    //#endregion integrations/access/only-tenants
}

pub mod create_token {
    use super::choose_scopes::read_orders;

    //#region integrations/access/create
    use halogen::ai::AccessTokens;
    use laravel::time::ToSpan;

    use crate::admin;
    use crate::models::{AccessToken, User};

    pub async fn warehouse_token(user: &User) -> laravel::Result<String> {
        let token = AccessTokens::<User>::of::<AccessToken>()
            .create(&admin::panel(), user, "Warehouse script")
            .grant(read_orders())
            .expires_in(7.days())
            .await?;
        Ok(token.plain_text().to_owned())
    }
    //#endregion integrations/access/create
}

pub mod revoke_tokens {
    //#region integrations/access/revoke
    use halogen::ai::AccessTokens;

    use crate::admin;
    use crate::models::{AccessToken, User};

    /// Stops every token of `user`, such as someone who left, on behalf of `by`.
    pub async fn revoke_tokens(by: &User, user: &User) -> laravel::Result<()> {
        let panel = admin::panel();
        let store = AccessTokens::<User>::of::<AccessToken>();
        for token in store.tokens(&panel, user).await? {
            store.revoke(&panel, by, user, &token.id).await?;
        }
        Ok(())
    }
    //#endregion integrations/access/revoke
}

pub mod let_users_create_tokens {
    use crate::admin::pages::Profile;

    //#region integrations/access/4
    use halogen::form::{AiAccess, Form, TextInput};

    pub fn components(form: Form<Profile>) -> Form<Profile> {
        form.components((
            TextInput::new(Profile::name).required().max_length(255),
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
