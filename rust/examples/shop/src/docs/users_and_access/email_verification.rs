//! The samples of docs/rust/users-and-access/email-verification.md.

pub mod enable_verified_address_gate {
    //#region users-and-access/email-verification/1
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .password_reset()
            .email_verification()
    }
    //#endregion users-and-access/email-verification/1
}

pub mod enable_verified_address_gate_2 {
    //#region users-and-access/email-verification/2
    use laravel::auth::{Authenticatable, MustVerifyEmail, RememberToken};
    use laravel::hash::PasswordHash;
    use laravel::mail::Address;
    use laravel::model::model;
    use laravel::time::Timestamp;

    #[model]
    #[derive(Authenticatable, MustVerifyEmail)]
    pub struct User {
        pub id: i64,
        pub name: String,
        pub email: String,
        pub email_verified_at: Option<Timestamp>,
        #[serde(skip)]
        pub password: PasswordHash,
        #[serde(skip)]
        pub remember_token: Option<RememberToken>,
    }

    /// Where password resets, verification links and email codes go.
    impl From<&User> for Address {
        fn from(user: &User) -> Self {
            Address::new(&user.email).with_name(&user.name)
        }
    }
    //#endregion users-and-access/email-verification/2
}
