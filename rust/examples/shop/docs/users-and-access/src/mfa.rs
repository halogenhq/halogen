//! The samples of docs/users/multi-factor-authentication.md.

pub mod configure_providers_required_enrollment {
    //#region users-and-access/mfa/1
    use halogen::Panel;
    use halogen::auth::{
        AppAuthentication, EmailAuthentication, MultiFactorAuthentication,
        PasskeyAuthentication,
    };
    use halogen_react::React;
    use laravel::auth::policy;

    use crate::admin::pages::ProfilePage;
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub struct SecurityPolicy;

    #[policy]
    impl SecurityPolicy {
        pub fn requires_multi_factor_authentication(user: &User) -> bool {
            user.is_admin()
        }
    }

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .profile::<ProfilePage>()
            .multi_factor_authentication(
                MultiFactorAuthentication::new()
                    .app(AppAuthentication::new().recoverable())
                    .email(EmailAuthentication::new())
                    .passkeys(PasskeyAuthentication::new())
                    .required_for(SecurityPolicy::requires_multi_factor_authentication),
            )
    }
    //#endregion users-and-access/mfa/1
}

pub mod sign_in_with_passkey {
    //#region users-and-access/mfa/passkey-login
    use halogen::Panel;
    use halogen::auth::{MultiFactorAuthentication, PasskeyAuthentication};
    use halogen_react::React;

    use crate::admin::pages::ProfilePage;
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .profile::<ProfilePage>()
            .multi_factor_authentication(
                MultiFactorAuthentication::new().passkeys(PasskeyAuthentication::new()),
            )
            .passkey_login()
    }
    //#endregion users-and-access/mfa/passkey-login
}

pub mod add_storage_user_model {
    //#region users-and-access/mfa/2
    use halogen::auth::{
        HasAppAuthentication, HasAppAuthenticationRecovery, HasEmailAuthentication,
        HasPasskeys, Passkey,
    };
    use laravel::auth::{Authenticatable, RememberToken};
    use laravel::crypt::Encrypted;
    use laravel::db::Json;
    use laravel::hash::PasswordHash;
    use laravel::model::model;
    use laravel::time::Timestamp;

    use crate::models::Role;

    #[model]
    #[derive(
        Authenticatable,
        laravel::auth::MustVerifyEmail,
        HasAppAuthentication,
        HasAppAuthenticationRecovery,
        HasEmailAuthentication,
        HasPasskeys,
    )]
    pub struct User {
        pub id: i64,
        pub name: String,
        pub email: String,
        pub email_verified_at: Option<Timestamp>,
        pub role: Role,
        #[serde(skip)]
        pub password: PasswordHash,
        #[serde(skip)]
        pub remember_token: Option<RememberToken>,
        #[serde(skip)]
        pub app_authentication_secret: Option<Encrypted<String>>,
        #[serde(skip)]
        pub app_authentication_last_step: Option<i64>,
        #[serde(skip)]
        pub app_authentication_recovery_codes: Option<Encrypted<Vec<String>>>,
        #[default]
        pub has_email_authentication: bool,
        #[serde(skip)]
        pub passkeys: Option<Json<Vec<Passkey>>>,
        pub created_at: Timestamp,
        pub updated_at: Timestamp,
    }
    //#endregion users-and-access/mfa/2
}

pub mod add_storage_user_model_2 {
    //#region users-and-access/mfa/3
    use laravel::db::Transaction;

    pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
        tx.schema()
            .alter("users", |table| {
                table.text("app_authentication_secret").nullable();
                table.big_integer("app_authentication_last_step").nullable();
                table.text("app_authentication_recovery_codes").nullable();
                table.boolean("has_email_authentication").default(false);
                table.json("passkeys").nullable();
            })
            .await
    }
    //#endregion users-and-access/mfa/3
}

pub mod configure_authenticator_codes {
    //#region users-and-access/mfa/4
    use halogen::auth::AppAuthentication;

    use crate::models::User;

    pub fn app_codes() -> AppAuthentication<User> {
        AppAuthentication::new()
            .recoverable()
            .recovery_code_count(10)
            .brand_name("Shop admin")
    }
    //#endregion users-and-access/mfa/4
}

pub mod reset_users_factors {
    //#region users-and-access/mfa/5
    use halogen::auth::{
        HasAppAuthentication, HasAppAuthenticationRecovery, HasEmailAuthentication,
        HasPasskeys,
    };

    use crate::models::User;

    pub async fn reset_second_factors(member: &mut User) -> laravel::Result<()> {
        member.save_app_authentication_secret(None).await?;
        member.save_app_authentication_recovery_codes(None).await?;
        member.save_email_authentication(false).await?;
        member
            .change_passkeys(|passkeys| {
                let had = !passkeys.is_empty();
                passkeys.clear();
                had
            })
            .await?;
        Ok(())
    }
    //#endregion users-and-access/mfa/5
}
