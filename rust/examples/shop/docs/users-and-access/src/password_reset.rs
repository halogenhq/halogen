//! The samples of docs/users/password-reset.md.

pub mod enable_recovery_pages {
    //#region users-and-access/password-reset/password-reset
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .password_reset()
    }
    //#endregion users-and-access/password-reset/password-reset
}

pub mod give_mail_address {
    pub struct User {
        pub name: String,
        pub email: String,
    }
    //#region users-and-access/password-reset/mail-address
    use laravel::mail::Address;

    /// Where the panel mails the user, such as a password reset link.
    impl From<&User> for Address {
        fn from(user: &User) -> Self {
            Address::new(&user.email).with_name(&user.name)
        }
    }
    //#endregion users-and-access/password-reset/mail-address
}

pub mod choose_recovery_paths {
    //#region users-and-access/password-reset/route-slugs
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .password_reset()
            .request_password_reset_route_slug("lost-password")
            .reset_password_route_slug("new-password")
    }
    //#endregion users-and-access/password-reset/route-slugs
}

pub mod customize_request_page {
    //#region users-and-access/password-reset/request-page
    use halogen::Status;
    use halogen::auth::{RequestPasswordReset, RequestPasswordResetFields};
    use halogen::form::{Callout, Form};

    use crate::models::User;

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
    //#endregion users-and-access/password-reset/request-page
}

pub mod customize_reset_page {
    //#region users-and-access/password-reset/reset-page
    use halogen::auth::{ResetPassword, ResetPasswordFields};
    use halogen::form::Form;

    use crate::models::User;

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
    //#endregion users-and-access/password-reset/reset-page
}

pub mod register_recovery_pages {
    use super::customize_request_page as forgot_password;
    use super::customize_reset_page as new_password;
    //#region users-and-access/password-reset/password-reset-pages
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .password_reset_pages::<
                forgot_password::ForgotPassword,
                new_password::NewPassword,
            >()
    }
    //#endregion users-and-access/password-reset/password-reset-pages
}

pub mod check_reset_request {
    //#region users-and-access/password-reset/request-check
    use std::net::{IpAddr, Ipv4Addr};

    use halogen::auth::RequestPasswordReset;
    use laravel::http::Request;
    use laravel::validation::InvalidInput;

    use crate::models::User;

    /// The office's address.
    const OFFICE: IpAddr = IpAddr::V4(Ipv4Addr::new(203, 0, 113, 10));

    pub struct ForgotPassword;

    impl RequestPasswordReset for ForgotPassword {
        type User = User;
        type Data = ();

        async fn authenticate(_data: (), request: &Request) -> laravel::Result<()> {
            if request.ip() == OFFICE {
                return Ok(());
            }
            Err(InvalidInput::new()
                .with("email", "Ask for a link from the office.")
                .into())
        }
    }
    //#endregion users-and-access/password-reset/request-check
}
