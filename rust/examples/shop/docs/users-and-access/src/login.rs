//! The samples of docs/users-and-access/login.md.

pub mod limit_failed_logins {
    //#region users-and-access/login/1
    use halogen::Panel;
    use halogen_react::React;
    use laravel::rate_limit::Limit;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .login_rate_limit(Limit::per_minute(10))
    }
    //#endregion users-and-access/login/1
}

pub mod make_every_attempt_take {
    //#region users-and-access/login/2
    use halogen::Panel;
    use halogen_react::React;
    use laravel::time::ToSpan;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .timebox(800.milliseconds())
    }
    //#endregion users-and-access/login/2
}

pub mod lay_out_login_form {
    //#region users-and-access/login/customize-auth-pages-1
    use halogen::Status;
    use halogen::auth::{Login, LoginFields};
    use halogen::form::{Callout, Form};

    use crate::models::User;

    /// The panel's login page: the login form under a notice that the panel is for the
    /// team.
    pub struct TeamLogin;

    impl Login for TeamLogin {
        type User = User;
        type Data = ();

        fn form(form: Form<()>, fields: LoginFields<()>) -> Form<()> {
            form.components((Callout::new("For the shop's team")
                .description("Ask an admin for an account.")
                .status(Status::Info),))
                .components(fields)
        }
    }
    //#endregion users-and-access/login/customize-auth-pages-1
}

pub mod lay_out_login_form_2 {
    mod login {
        use halogen::auth::Login;
        pub struct TeamLogin;
        impl Login for TeamLogin {
            type User = crate::models::User;
            type Data = ();
        }
    }
    //#region users-and-access/login/customize-auth-pages-2
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .login::<login::TeamLogin>()
    }
    //#endregion users-and-access/login/customize-auth-pages-2
}

pub mod arrange_supplied_fields {
    //#region users-and-access/login/customize-auth-pages-3
    use halogen::auth::{Login, LoginFields};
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

    use halogen::auth::Login;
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

pub mod collect_extra_input {
    //#region users-and-access/login/customize-auth-pages-5
    use halogen::Input;
    use halogen::auth::{Login, LoginFields};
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
            form.components(fields).components((Checkbox::new(
                TeamAccount::acknowledges_team_account,
            )
            .label("I am using my own team account")
            .accepted(),))
        }
    }
    //#endregion users-and-access/login/customize-auth-pages-5
}

pub mod replace_password_reset_pages {
    //#region users-and-access/login/customize-auth-pages-6
    use halogen::Panel;
    use halogen::Status;
    use halogen::auth::{
        RequestPasswordReset, RequestPasswordResetFields, ResetPassword,
        ResetPasswordFields,
    };
    use halogen::form::{Callout, Form};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub struct ForgotPassword;

    impl RequestPasswordReset for ForgotPassword {
        type User = User;
        type Data = ();

        fn form(form: Form<()>, fields: RequestPasswordResetFields<()>) -> Form<()> {
            form.components((Callout::new("Use your work address")
                .description("The link goes to the address you log in with.")
                .status(Status::Info),))
                .components(fields)
        }
    }

    pub struct NewPassword;

    impl ResetPassword for NewPassword {
        type User = User;
        type Data = ();

        fn form(form: Form<()>, fields: ResetPasswordFields<()>) -> Form<()> {
            let ResetPasswordFields {
                email,
                password,
                password_confirmation,
            } = fields;
            form.components((
                email,
                password.helper_text("Choose a strong password."),
                password_confirmation,
            ))
        }
    }

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .password_reset_pages::<ForgotPassword, NewPassword>()
    }
    //#endregion users-and-access/login/customize-auth-pages-6
}
