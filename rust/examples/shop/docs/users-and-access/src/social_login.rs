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
    use laravel::time::Timestamp;

    #[model]
    #[derive(Authenticatable)]
    pub struct User {
        pub id: i64,
        pub email: String,
        pub email_verified_at: Option<Timestamp>,
        #[serde(skip)]
        pub password: Option<PasswordHash>,
        #[serde(skip)]
        pub remember_token: Option<RememberToken>,
    }

    //#region users-and-access/social-login/3
    use halogen::accounts::HasSocialLogin;
    use laravel::auth::social;
    use laravel::model::update;

    impl HasSocialLogin for User {
        async fn find_for_social_login(
            profile: &social::User,
        ) -> laravel::Result<Option<Self>> {
            let Some(email) = profile.verified_email() else {
                return Ok(None);
            };
            let Some(mut user) = User::first_where(User::email.eq(email)).await? else {
                return Ok(None);
            };
            if user.email_verified_at.is_none() {
                update!(user {
                    password: None,
                    email_verified_at: laravel::now()
                })
                .await?;
            }
            Ok(Some(user))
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

pub mod choose_an_account {
    use halogen::Panel;
    use halogen::accounts::social::Provider;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/social-login/parameters
            .social_login([Provider::google().with([("prompt", "select_account")])])
        //#endregion users-and-access/social-login/parameters
    }
}
