//! The samples of docs/users/social-login.md.

pub mod offer_providers {
    use halogen::Panel;
    use halogen::accounts::social::Provider;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/social-login/1
            .social_login([Provider::github(), Provider::google()])
        //#endregion users-and-access/social-login/1
    }
}

pub mod match_returned_profile {
    use laravel::auth::{Authenticatable, RememberToken};
    use laravel::hash::PasswordHash;
    use laravel::model::model;

    #[model]
    #[derive(Authenticatable)]
    pub struct User {
        pub id: i64,
        pub email: String,
        #[serde(skip)]
        pub password: PasswordHash,
        #[serde(skip)]
        pub remember_token: Option<RememberToken>,
    }

    //#region users-and-access/social-login/3
    use halogen::accounts::HasSocialLogin;
    use laravel::auth::social;

    impl HasSocialLogin for User {
        async fn find_for_social_login(
            profile: &social::User,
        ) -> laravel::Result<Option<Self>> {
            match profile.verified_email() {
                Some(email) => User::query().filter(User::email.eq(email)).first().await,
                None => Ok(None),
            }
        }
    }
    //#endregion users-and-access/social-login/3
}

pub mod customize_offered_button {
    use halogen::accounts::social::Provider;
    use halogen::{Icon, Panel};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/social-login/4
            .social_login([
                Provider::microsoft()
                    .label("Shop account")
                    .icon(Icon::KeyRound),
                Provider::new("gitlab")
                    .label("GitLab")
                    .scopes(["read_user"]),
            ])
        //#endregion users-and-access/social-login/4
    }
}
