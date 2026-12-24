//! The samples of docs/users/multi-factor-authentication.md.

pub mod turn_on {
    use halogen::Panel;
    use halogen::accounts::{AppAuthentication, MultiFactorAuthentication};
    use halogen_react::React;

    use crate::admin::pages::ProfilePage;
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/mfa/turn-on
            .profile::<ProfilePage>()
            .multi_factor_authentication(
                MultiFactorAuthentication::new().app(AppAuthentication::new()),
            )
        //#endregion users-and-access/mfa/turn-on
    }
}

pub mod require_everyone {
    //#region users-and-access/mfa/required
    use halogen::accounts::{AppAuthentication, MultiFactorAuthentication};

    use crate::models::User;

    pub fn second_factors() -> MultiFactorAuthentication<User> {
        MultiFactorAuthentication::new()
            .app(AppAuthentication::new().recoverable())
            .required()
    }
    //#endregion users-and-access/mfa/required
}

pub mod require_admins {
    //#region users-and-access/mfa/1
    use halogen::accounts::{AppAuthentication, MultiFactorAuthentication};
    use laravel::auth::policy;

    use crate::models::User;

    pub struct SecurityPolicy;

    #[policy]
    impl SecurityPolicy {
        pub fn requires_second_factor(user: &User) -> bool {
            user.is_admin()
        }
    }

    pub fn second_factors() -> MultiFactorAuthentication<User> {
        MultiFactorAuthentication::new()
            .app(AppAuthentication::new().recoverable())
            .required_for(SecurityPolicy::requires_second_factor)
    }
    //#endregion users-and-access/mfa/1
}

pub mod sign_in_with_passkey {
    use halogen::Panel;
    use halogen::accounts::{MultiFactorAuthentication, PasskeyAuthentication};
    use halogen_react::React;

    use crate::admin::pages::ProfilePage;
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/mfa/passkey-login
            .profile::<ProfilePage>()
            .multi_factor_authentication(
                MultiFactorAuthentication::new().passkeys(PasskeyAuthentication::new()),
            )
            .passkey_login()
        //#endregion users-and-access/mfa/passkey-login
    }
}

pub mod add_storage_user_model {
    //#region users-and-access/mfa/2
    use halogen::accounts::{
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
    //#region users-and-access/mfa/brand-name
    use halogen::accounts::AppAuthentication;

    use crate::models::User;

    pub fn app_codes() -> AppAuthentication<User> {
        AppAuthentication::new().brand_name("Shop admin")
    }
    //#endregion users-and-access/mfa/brand-name
}

pub mod give_recovery_codes {
    //#region users-and-access/mfa/4
    use halogen::accounts::AppAuthentication;

    use crate::models::User;

    pub fn app_codes() -> AppAuthentication<User> {
        AppAuthentication::new()
            .recoverable()
            .recovery_code_count(10)
    }
    //#endregion users-and-access/mfa/4
}

pub mod keep_recovery_codes {
    //#region users-and-access/mfa/without-recovery-code-regeneration
    use halogen::accounts::AppAuthentication;

    use crate::models::User;

    pub fn app_codes() -> AppAuthentication<User> {
        AppAuthentication::new()
            .recoverable()
            .without_recovery_code_regeneration()
    }
    //#endregion users-and-access/mfa/without-recovery-code-regeneration
}

pub mod email_codes {
    //#region users-and-access/mfa/code-expiry
    use halogen::accounts::{EmailAuthentication, MultiFactorAuthentication};
    use laravel::time::ToSpan;

    use crate::models::User;

    pub fn second_factors() -> MultiFactorAuthentication<User> {
        MultiFactorAuthentication::new()
            .email(EmailAuthentication::new().code_expiry(10.minutes()))
    }
    //#endregion users-and-access/mfa/code-expiry
}

pub mod offer_passkeys {
    //#region users-and-access/mfa/passkeys
    use halogen::accounts::{MultiFactorAuthentication, PasskeyAuthentication};

    use crate::models::User;

    pub fn second_factors() -> MultiFactorAuthentication<User> {
        MultiFactorAuthentication::new().passkeys(PasskeyAuthentication::new())
    }
    //#endregion users-and-access/mfa/passkeys
}

pub mod write_provider {
    //#region users-and-access/mfa/custom-provider
    use halogen::accounts::{
        Challenge, ChallengeInput, MultiFactorAuthenticationProvider,
        MultiFactorAuthenticationProviderActions, Prepared,
    };
    use halogen::custom::BoxFuture;
    use halogen::i18n::Label;
    use laravel::http::client;

    use super::report_lost_fob::ReportLostFob;
    use crate::models::User;

    pub struct KeyFobs;

    impl MultiFactorAuthenticationProvider<User> for KeyFobs {
        fn id(&self) -> &'static str {
            "key-fob"
        }

        fn label(&self) -> Option<Label> {
            Some("Key fob".into())
        }

        fn is_enabled(&self, user: &User) -> bool {
            user.key_fob_serial.is_some()
        }

        fn input(&self) -> ChallengeInput {
            ChallengeInput::Code { length: 6 }
        }

        fn find_user<'a>(&'a self, id: i64) -> BoxFuture<'a, Option<User>> {
            Box::pin(async move { User::find(id).await })
        }

        fn prepare<'a>(
            &'a self,
            _challenge: Challenge<'a, User>,
        ) -> BoxFuture<'a, Prepared> {
            Box::pin(async { Ok(Prepared::Ready) })
        }

        fn verify<'a>(
            &'a self,
            challenge: Challenge<'a, User>,
            answer: &'a str,
        ) -> BoxFuture<'a, bool> {
            Box::pin(async move {
                let response = client::post("https://fobs.example.com/verify")
                    .form([("user", challenge.user.email.as_str()), ("code", answer)])
                    .await?;
                Ok(response.successful())
            })
        }

        fn disable<'a>(&'a self, user: &'a mut User) -> BoxFuture<'a, ()> {
            Box::pin(async move {
                client::post("https://fobs.example.com/revoke")
                    .form([("user", user.email.as_str())])
                    .ensure_successful()
                    .await?;
                user.update().key_fob_serial(None::<String>).await
            })
        }

        fn actions(
            &self,
            actions: MultiFactorAuthenticationProviderActions<User>,
        ) -> MultiFactorAuthenticationProviderActions<User> {
            actions.add::<ReportLostFob>()
        }
    }
    //#endregion users-and-access/mfa/custom-provider
}

pub mod report_lost_fob {
    //#region users-and-access/mfa/provider-action
    use halogen::action::PanelAction;
    use halogen::{Action, ActionDefinition, ActionResult};
    use laravel::auth::Access;
    use laravel::http::client;

    use crate::models::User;

    #[derive(Action)]
    pub struct ReportLostFob;

    impl PanelAction<User> for ReportLostFob {
        type Input = ();

        fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
            definition.requires_confirmation()
        }

        async fn authorize(user: &User) -> laravel::Result<Access> {
            Ok(user.key_fob_serial.is_some().into())
        }

        async fn handle(user: &User, _input: ()) -> laravel::Result<ActionResult> {
            client::post("https://fobs.example.com/replace")
                .form([("user", user.email.as_str())])
                .ensure_successful()
                .await?;
            Ok(ActionResult::success("A new fob is on its way."))
        }
    }
    //#endregion users-and-access/mfa/provider-action
}

pub mod add_provider {
    use super::write_provider::KeyFobs;

    //#region users-and-access/mfa/provider
    use halogen::accounts::{AppAuthentication, MultiFactorAuthentication};

    use crate::models::User;

    pub fn second_factors() -> MultiFactorAuthentication<User> {
        MultiFactorAuthentication::new()
            .app(AppAuthentication::new().recoverable())
            .provider(KeyFobs)
    }
    //#endregion users-and-access/mfa/provider
}

pub mod add_provider_to_panel {
    use super::write_provider::KeyFobs;

    use halogen::Panel;
    use halogen_react::React;

    use crate::admin::pages::ProfilePage;
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/mfa/panel-provider
            .profile::<ProfilePage>()
            .multi_factor_authentication_provider(KeyFobs)
        //#endregion users-and-access/mfa/panel-provider
    }
}

pub mod ask_in_own_page {
    //#region users-and-access/mfa/ask-again
    use halogen::accounts::{
        Challenge, EmailAuthentication, Prepared, attempt_challenge,
    };

    use crate::models::User;

    const PAGE: &str = "/bank-details";

    pub async fn mail_code(user: &User, session: &str) -> laravel::Result<Prepared> {
        let challenge = Challenge::new(user, PAGE, session);
        EmailAuthentication::new().send_code(challenge).await
    }

    pub async fn passes(user: &User, session: &str, code: &str) -> laravel::Result<bool> {
        attempt_challenge("/admin", &user.id.to_string()).await??;
        let challenge = Challenge::new(user, PAGE, session);
        EmailAuthentication::new()
            .verify_code(challenge, code)
            .await
    }
    //#endregion users-and-access/mfa/ask-again
}

pub mod reset_users_factors {
    //#region users-and-access/mfa/5
    use halogen::accounts::{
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
