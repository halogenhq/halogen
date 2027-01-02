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
//! through `laravel::auth::social`; [`HasImpersonation`], which lets a user act as another
//! through [`ImpersonateAction`](crate::action::ImpersonateAction); and [`HasAccountDeletion`], which
//! lets a user delete their own account from the profile. [`forget_user`] erases one from the tables that the panels
//! keep.

use laravel::str::Str;
use unicode_normalization::UnicodeNormalization;
use unicode_properties::{GeneralCategoryGroup, UnicodeGeneralCategory};

pub(crate) mod account_deletion;
pub(crate) mod app_authentication;
pub(crate) mod confirmation;
pub(crate) mod current_password;
pub(crate) mod devices;
mod email_authentication;
pub(crate) mod email_change;
pub(crate) mod forget;
pub(crate) mod guard;
pub(crate) mod idle;
pub(crate) mod impersonation;
pub(crate) mod logins;
pub(crate) mod marks;
mod mfa;
pub(crate) mod multi_factor_authentication;
mod pages;
pub(crate) mod registration;
pub mod social;
pub(crate) mod timebox;
mod user_agent;

pub use self::account_deletion::HasAccountDeletion;
pub use self::app_authentication::{AppAuthentication, HasAppAuthentication, HasAppAuthenticationRecovery};
pub use self::confirmation::{record_login, require_password_confirmation};
pub use self::current_password::check_current_password;
pub use self::email_authentication::{EmailAuthentication, HasEmailAuthentication};
pub use self::email_change::{HasEmailChangeVerification, request_email_change};
pub(crate) use self::forget::{ForgetsUsers, forget_in};
pub use self::forget::{Forgotten, forget_user};
pub use self::impersonation::HasImpersonation;
#[cfg(feature = "passkeys")]
pub use self::mfa::passkey::{HasPasskeys, Passkey, PasskeyAuthentication};
pub use self::mfa::provider::{
    Challenge, ChallengeInput, MultiFactorAuthenticationProvider, MultiFactorAuthenticationProviderActions, Prepared,
    attempt_challenge,
};
pub use self::multi_factor_authentication::MultiFactorAuthentication;
pub(crate) use self::pages::{
    AuthRoutes, EMAIL, LOGIN_PATH, REGISTRATION_PATH, REQUEST_PASSWORD_RESET_PATH, RESET_PASSWORD_PATH, login_form,
    request_password_reset_form, reset_password_form, validate,
};
pub use self::pages::{
    Login, LoginFields, PanelLogin, PanelRequestPasswordReset, PanelResetPassword, RequestPasswordReset,
    RequestPasswordResetFields, ResetPassword, ResetPasswordFields,
};
pub(crate) use self::registration::registration_form;
pub use self::registration::{NewAccount, Registration, RegistrationFields};
pub use self::social::HasSocialLogin;
#[cfg(feature = "passkeys")]
pub use halogen_macros::HasPasskeys;
pub use halogen_macros::{HasAppAuthentication, HasAppAuthenticationRecovery, HasEmailAuthentication};

// As Laravel's login throttle counts it, so that a login's other spellings that the database matches share its limit:
// another case, accents, fullwidth letters and characters that don't show, some of which `ascii` writes out.
pub(crate) fn login_key(login: &str) -> String {
    let letters: String = login
        .nfkd()
        .filter(|letter| {
            !matches!(
                letter.general_category_group(),
                GeneralCategoryGroup::Mark | GeneralCategoryGroup::Other
            )
        })
        .collect();
    letters.ascii().trim().to_lowercase()
}

pub(crate) fn user_param<U: laravel::auth::Authenticatable>(user: &U) -> laravel::Result<String> {
    Ok(serde_json::to_string(&user.auth_id())?)
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::login_key;

    #[derive(serde::Deserialize)]
    struct Vectors {
        same: Vec<Same>,
        apart: Vec<String>,
    }

    #[derive(serde::Deserialize)]
    struct Same {
        login: String,
        spellings: Vec<String>,
    }

    #[test]
    fn a_throttle_counts_logins_as_the_vectors_do() {
        let vectors: Vectors =
            serde_json::from_str(include_str!("../../../../conformance/vectors/login-keys.json")).unwrap();
        for Same { login, spellings } in vectors.same {
            for spelling in spellings {
                assert_eq!(login_key(&spelling), login_key(&login), "{}", spelling.escape_unicode());
            }
        }
        let mut logins = HashMap::from([(login_key(""), String::new())]);
        for login in vectors.apart {
            let other = logins.insert(login_key(&login), login.clone());
            assert_eq!(other, None, "{login}");
        }
    }

    #[test]
    fn a_login_in_either_kana_shares_its_key() {
        assert_eq!(login_key("ひろ"), login_key("ヒロ"));
    }
}
