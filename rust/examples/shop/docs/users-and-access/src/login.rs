//! The samples of docs/users/login.md.

pub mod limit_failed_logins {
    use halogen::Panel;
    use halogen_react::React;
    use laravel::rate_limit::Limit;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/login/1
            .login_rate_limit(Limit::per_minute(10))
        //#endregion users-and-access/login/1
    }
}

pub mod make_every_attempt_take {
    use halogen::Panel;
    use halogen_react::React;
    use laravel::time::ToSpan;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/login/2
            .timebox(800.milliseconds())
        //#endregion users-and-access/login/2
    }
}

pub mod log_out_when_idle {
    use halogen::Panel;
    use halogen_react::React;
    use laravel::time::ToSpan;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/login/idle-timeout
            .idle_timeout(15.minutes())
        //#endregion users-and-access/login/idle-timeout
    }
}

pub mod limit_login_lifetime {
    use halogen::Panel;
    use halogen_react::React;
    use laravel::time::ToSpan;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/login/login-lifetime
            .login_lifetime(8.hours())
        //#endregion users-and-access/login/login-lifetime
    }
}

pub mod lay_out_login_form {
    //#region users-and-access/login/customize-auth-pages-1
    use halogen::Status;
    use halogen::accounts::{Login, LoginFields};
    use halogen::form::{Callout, Form};

    use crate::models::User;

    /// The panel's login page: the login form under a notice that the panel is for the
    /// team.
    pub struct TeamLogin;

    impl Login for TeamLogin {
        type User = User;
        type Data = ();

        fn form(form: Form<()>, fields: LoginFields<()>) -> Form<()> {
            form.components([Callout::new("For the shop's team")
                .description("Ask an admin for an account.")
                .status(Status::Info)])
                .components(fields)
        }
    }
    //#endregion users-and-access/login/customize-auth-pages-1
}

pub mod lay_out_login_form_2 {
    use super::lay_out_login_form as login;
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/login/customize-auth-pages-2
            .login::<login::TeamLogin>()
        //#endregion users-and-access/login/customize-auth-pages-2
    }
}

pub mod arrange_supplied_fields {
    //#region users-and-access/login/customize-auth-pages-3
    use halogen::accounts::{Login, LoginFields};
    use halogen::form::{Form, Section};

    use crate::models::User;

    pub struct TeamLogin;

    impl Login for TeamLogin {
        type User = User;
        type Data = ();

        fn form(form: Form<()>, fields: LoginFields<()>) -> Form<()> {
            let LoginFields {
                login,
                password,
                remember,
                ..
            } = fields;
            form.components((
                Section::new("Your account").schema((
                    login.helper_text("The address your invitation went to."),
                    password,
                )),
                remember,
            ))
        }
    }
    //#endregion users-and-access/login/customize-auth-pages-3
}

pub mod check_request_credentials {
    //#region users-and-access/login/customize-auth-pages-4
    use std::net::IpAddr;

    use halogen::accounts::Login;
    use laravel::http::Request;
    use laravel::validation::InvalidInput;

    use crate::models::User;

    /// The office's and the warehouse's addresses.
    const SHOP_NETWORK: [IpAddr; 2] = [
        IpAddr::V4(std::net::Ipv4Addr::new(203, 0, 113, 10)),
        IpAddr::V4(std::net::Ipv4Addr::new(203, 0, 113, 20)),
    ];

    pub struct TeamLogin;

    impl Login for TeamLogin {
        type User = User;
        type Data = ();

        async fn authenticate(_data: (), request: &Request) -> laravel::Result<()> {
            if SHOP_NETWORK.contains(&request.ip()) {
                return Ok(());
            }
            Err(InvalidInput::new()
                .with("email", "Log in from the office or the warehouse.")
                .into())
        }
    }
    //#endregion users-and-access/login/customize-auth-pages-4
}

pub mod lowercase_address {
    //#region users-and-access/login/lowercase
    use halogen::accounts::{Login, LoginFields};
    use halogen::form::Form;
    use halogen::json::Value;

    use crate::models::User;

    pub struct TeamLogin;

    impl Login for TeamLogin {
        type User = User;
        type Data = ();

        fn form(form: Form<()>, fields: LoginFields<()>) -> Form<()> {
            let LoginFields {
                login,
                password,
                remember,
                ..
            } = fields;
            form.components((
                login.dehydrate_state_with(|email| match email {
                    Value::String(email) => Value::String(email.to_lowercase()),
                    other => other,
                }),
                password,
                remember,
            ))
        }
    }
    //#endregion users-and-access/login/lowercase
}

pub mod collect_extra_input {
    //#region users-and-access/login/customize-auth-pages-5
    use halogen::Input;
    use halogen::accounts::{Login, LoginFields};
    use halogen::form::{Checkbox, Form};
    use serde::{Deserialize, Serialize};

    use crate::models::User;

    #[derive(Input, Serialize, Deserialize)]
    pub struct TeamAccount {
        pub acknowledges_team_account: bool,
    }

    pub struct TeamLogin;

    impl Login for TeamLogin {
        type User = User;
        type Data = TeamAccount;

        fn form(
            form: Form<TeamAccount>,
            fields: LoginFields<TeamAccount>,
        ) -> Form<TeamAccount> {
            form.components(fields).components([Checkbox::new(
                TeamAccount::acknowledges_team_account,
            )
            .label("I am using my own team account")
            .accepted()])
        }
    }
    //#endregion users-and-access/login/customize-auth-pages-5
}

pub mod hide_reveal_button {
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/login/without-revealable-passwords
            .without_revealable_passwords()
        //#endregion users-and-access/login/without-revealable-passwords
    }
}

pub mod log_in_by_username {
    //#region users-and-access/login/login-field
    use laravel::auth::{Authenticatable, MustVerifyEmail, RememberToken};
    use laravel::hash::PasswordHash;
    use laravel::model::model;
    use laravel::time::Timestamp;

    #[model]
    #[derive(Authenticatable, MustVerifyEmail)]
    pub struct User {
        pub id: i64,
        pub name: String,
        #[auth(username)]
        pub username: String,
        pub email: String,
        pub email_verified_at: Option<Timestamp>,
        #[serde(skip)]
        pub password: PasswordHash,
        #[serde(skip)]
        pub remember_token: Option<RememberToken>,
    }
    //#endregion users-and-access/login/login-field
}

pub mod use_own_login_page {
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/login/without-login
            .without_login()
        //#endregion users-and-access/login/without-login
    }
}

pub mod log_in_without_password {
    use halogen::Panel;
    use halogen::accounts::social::Provider;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/login/without-password-login
            .social_login([Provider::github()])
            .without_password_login()
        //#endregion users-and-access/login/without-password-login
    }
}

pub mod record_own_login {
    //#region users-and-access/login/record-login
    use laravel::auth::Auth;
    use laravel::http::Redirect;
    use laravel::session::Session;

    use crate::http::home;
    use crate::models::User;

    pub async fn enter_panel(
        auth: Auth<User>,
        session: Session,
        user: User,
    ) -> laravel::Result<Redirect> {
        auth.login(&user).await?;
        halogen::accounts::record_login(&session, &user)?;

        Ok(Redirect::intended(home, ()))
    }
    //#endregion users-and-access/login/record-login
}
