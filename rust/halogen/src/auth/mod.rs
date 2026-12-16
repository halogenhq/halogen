//! The panel's login pages as types: [`Login`], [`RequestPasswordReset`] and [`ResetPassword`],
//! whose forms and checks a host overrides, and which [`Panel::login`](crate::Panel::login) and
//! [`Panel::password_reset_pages`](crate::Panel::password_reset_pages) register.
//!
//! The second factors that a panel asks for after the password: [`AppAuthentication`], codes from an
//! authenticator app with recovery codes, [`EmailAuthentication`], codes sent by email, and
//! [`PasskeyAuthentication`], a passkey. Each is a [`MultiFactorAuthenticationProvider`], whose user
//! type derives its trait, as `#[derive(HasAppAuthentication)]` on the `#[model]` user.
//!
//! The account flows beyond the login: [`Registration`], the page where guests sign up;
//! [`HasEmailChangeVerification`] with [`request_email_change`], which changes an address only once
//! the new one is verified; [`HasSocialLogin`] with the [`social`] providers, which log users in
//! through `laravel::auth::social`; and [`HasImpersonation`], which lets a user act as another
//! through [`ImpersonateAction`](crate::action::ImpersonateAction).

use laravel::str::Str;

pub(crate) mod app_authentication;
pub(crate) mod confirmation;
pub(crate) mod current_password;
mod email_authentication;
pub(crate) mod email_change;
pub(crate) mod impersonation;
mod mfa;
pub(crate) mod multi_factor_authentication;
mod pages;
pub(crate) mod registration;
pub mod social;
pub(crate) mod timebox;

pub use self::app_authentication::{AppAuthentication, HasAppAuthentication, HasAppAuthenticationRecovery};
pub use self::current_password::check_current_password;
pub use self::email_authentication::{EmailAuthentication, HasEmailAuthentication};
pub use self::email_change::{HasEmailChangeVerification, request_email_change};
pub use self::impersonation::HasImpersonation;
#[cfg(feature = "passkeys")]
pub use self::mfa::passkey::{HasPasskeys, Passkey, PasskeyAuthentication};
pub use self::mfa::provider::{
    BoxMultiFactorAuthenticationProvider, Challenge, ChallengeInput, MultiFactorAuthenticationProvider, Prepared,
    ProviderActions, attempt_challenge,
};
pub use self::multi_factor_authentication::MultiFactorAuthentication;
pub(crate) use self::pages::{AuthRoutes, AuthSlugs, EMAIL, validate};
pub use self::pages::{
    Login, LoginFields, PanelLogin, PanelRequestPasswordReset, PanelResetPassword, RequestPasswordReset,
    RequestPasswordResetFields, ResetPassword, ResetPasswordFields,
};
pub use self::registration::{NewAccount, Registration, RegistrationFields};
pub use self::social::HasSocialLogin;
#[cfg(feature = "passkeys")]
pub use halogen_macros::HasPasskeys;
pub use halogen_macros::{HasAppAuthentication, HasAppAuthenticationRecovery, HasEmailAuthentication};

// As Laravel's login throttle counts it, so that a login's other spellings that the database matches share its limit.
pub(crate) fn login_key(login: &str) -> String {
    login.trim().ascii().to_lowercase()
}

pub(crate) fn user_param<U: laravel::auth::Authenticatable>(user: &U) -> laravel::Result<String> {
    Ok(serde_json::to_string(&user.auth_id())?)
}
