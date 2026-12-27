//! The samples of docs/users/company-login.md.

pub mod okta {
    //#region users-and-access/company-login/provider
    use laravel::auth::social::{self, Driver, Profile, Tokens};

    pub struct Okta;

    impl Driver for Okta {
        fn authorize_url(&self) -> String {
            "https://acme.okta.com/oauth2/v1/authorize".to_owned()
        }

        fn token_url(&self) -> String {
            "https://acme.okta.com/oauth2/v1/token".to_owned()
        }

        fn scopes(&self) -> &[&str] {
            &["openid", "profile", "email", "groups"]
        }

        async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, social::Error> {
            tokens
                .user_info("https://acme.okta.com/oauth2/v1/userinfo")
                .await
        }
    }
    //#endregion users-and-access/company-login/provider
}

pub mod register {
    use laravel::Application;
    use laravel::foundation::ApplicationBuilder;

    use super::okta::Okta;

    pub fn configure() -> ApplicationBuilder {
        Application::configure()
            //#region users-and-access/company-login/register
            .with_services(|app| {
                app.social().extend("okta", |_| Okta);
            })
        //#endregion users-and-access/company-login/register
    }
}

pub mod offer {
    use halogen::Panel;
    use halogen::accounts::social::Provider;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/company-login/panel
            .social_login([Provider::new("okta").label("Acme")])
            .without_password_login()
        //#endregion users-and-access/company-login/panel
    }
}

pub mod team {
    use laravel::auth::{Authenticatable, RememberToken};
    use laravel::hash::PasswordHash;
    use laravel::model::model;
    use laravel::time::Timestamp;

    use crate::models::Role;

    #[model]
    #[derive(Authenticatable)]
    pub struct User {
        pub id: i64,
        pub name: String,
        pub email: String,
        pub email_verified_at: Option<Timestamp>,
        #[serde(skip)]
        pub password: Option<PasswordHash>,
        #[serde(skip)]
        pub remember_token: Option<RememberToken>,
        pub role: Role,
        #[serde(skip)]
        pub okta_id: Option<String>,
    }

    //#region users-and-access/company-login/groups
    use halogen::accounts::HasSocialLogin;
    use laravel::auth::social;
    use laravel::model::{create, update};

    /// The role that the user's groups give, if any.
    fn role_of(profile: &social::User) -> Option<Role> {
        let groups = profile.raw["groups"].as_array()?;
        if groups.iter().any(|group| group == "shop-admins") {
            return Some(Role::Admin);
        }
        groups
            .iter()
            .any(|group| group == "shop-staff")
            .then_some(Role::Staff)
    }

    impl HasSocialLogin for User {
        async fn find_for_social_login(
            profile: &social::User,
        ) -> laravel::Result<Option<Self>> {
            let Some(role) = role_of(profile) else {
                return Ok(None);
            };
            if let Some(mut user) =
                User::first_where(User::okta_id.eq(&profile.id)).await?
            {
                update!(user { role: role }).await?;
                return Ok(Some(user));
            }
            let Some(email) = profile.verified_email().map(str::to_lowercase) else {
                return Ok(None);
            };
            if let Some(mut user) = User::first_where(User::email.eq(&email)).await? {
                if user.okta_id.is_some() {
                    return Ok(None);
                }
                if user.email_verified_at.is_none() {
                    update!(user {
                        password: None,
                        email_verified_at: laravel::now()
                    })
                    .await?;
                }
                update!(user {
                    okta_id: &profile.id,
                    role: role
                })
                .await?;
                return Ok(Some(user));
            }
            let user = create!(User {
                name: profile.name.as_deref().unwrap_or(&email),
                email: &email,
                email_verified_at: laravel::now(),
                okta_id: &profile.id,
                role: role,
            })
            .await?;
            Ok(Some(user))
        }
    }
    //#endregion users-and-access/company-login/groups
}

pub mod emergency {
    use halogen::Panel;
    use halogen::accounts::social::Provider;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    //#region users-and-access/company-login/emergency
    pub fn panel() -> Panel<User> {
        let panel = Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .social_login([Provider::new("okta").label("Acme")]);

        if std::env::var("ADMIN_PASSWORD_LOGIN").as_deref() == Ok("true") {
            panel
        } else {
            panel.without_password_login()
        }
    }
    //#endregion users-and-access/company-login/emergency
}
