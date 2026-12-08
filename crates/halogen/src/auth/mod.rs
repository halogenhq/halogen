//! The panel's login pages as types: [`Login`], [`RequestPasswordReset`] and [`ResetPassword`],
//! whose forms and checks a host overrides, and which [`Panel::login`](crate::Panel::login) and
//! [`Panel::password_reset_pages`](crate::Panel::password_reset_pages) register.
//!
//! The second factors that a panel asks for after the password: [`AppAuthentication`], codes from an
//! authenticator app with recovery codes, [`EmailAuthentication`], codes sent by email, and
//! [`PasskeyAuthentication`], a passkey. Each is a [`MultiFactorAuthenticationProvider`], whose user
//! type derives its trait, as `#[derive(HasAppAuthentication)]` on the `#[model]` user.

pub(crate) mod app_authentication;
mod email_authentication;
mod mfa {
    pub(super) mod provider;

    #[cfg(feature = "passkeys")]
    pub(super) mod passkey;
}
pub(crate) mod multi_factor_authentication;
mod pages;

pub use self::app_authentication::{AppAuthentication, HasAppAuthentication, HasAppAuthenticationRecovery};
pub use self::email_authentication::{EmailAuthentication, HasEmailAuthentication};
#[cfg(feature = "passkeys")]
pub use self::mfa::passkey::{HasPasskeys, Passkey, PasskeyAuthentication};
pub use self::mfa::provider::{
    BoxMultiFactorAuthenticationProvider, Challenge, ChallengeInput, MultiFactorAuthenticationProvider, Prepared,
    attempt_challenge,
};
pub use self::multi_factor_authentication::MultiFactorAuthentication;
pub(crate) use self::pages::{AuthRoutes, AuthSlugs, validate};
pub use self::pages::{
    Login, LoginFields, PanelLogin, PanelRequestPasswordReset, PanelResetPassword, RequestPasswordReset,
    RequestPasswordResetFields, ResetPassword, ResetPasswordFields,
};
#[cfg(feature = "passkeys")]
pub use halogen_macros::HasPasskeys;
pub use halogen_macros::{HasAppAuthentication, HasAppAuthenticationRecovery, HasEmailAuthentication};
