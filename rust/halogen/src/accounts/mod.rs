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
//! lets a user delete their own account from the profile.

use laravel::str::Str;
use unicode_normalization::UnicodeNormalization;
use unicode_properties::{GeneralCategoryGroup, UnicodeGeneralCategory};

pub(crate) mod account_deletion;
pub(crate) mod app_authentication;
pub(crate) mod confirmation;
pub(crate) mod current_password;
mod email_authentication;
pub(crate) mod email_change;
pub(crate) mod impersonation;
pub(crate) mod marks;
mod mfa;
pub(crate) mod multi_factor_authentication;
mod pages;
pub(crate) mod registration;
pub mod social;
pub(crate) mod timebox;

pub use self::account_deletion::HasAccountDeletion;
pub use self::app_authentication::{AppAuthentication, HasAppAuthentication, HasAppAuthenticationRecovery};
pub use self::confirmation::record_login;
pub use self::current_password::check_current_password;
pub use self::email_authentication::{EmailAuthentication, HasEmailAuthentication};
pub use self::email_change::{HasEmailChangeVerification, request_email_change};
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

    #[test]
    fn a_logins_other_spellings_share_its_key() {
        for (plain, spellings) in [
            (
                "ana@example.com",
                &[
                    " Ana@Example.com ",
                    "ána@example.com",
                    "a\u{301}na@example.com",
                    "a\u{301}\u{301}\u{20dd}na@example.com",
                    "a\u{64e}na@example.com",
                    "a\u{903}na@example.com",
                    "a\u{200b}na@example.com",
                    "\u{feff}a\u{200d}\u{2060}na@example.com",
                    "a\u{ad}\u{fe0f}\u{e0100}na@example.com",
                    "a\u{e0061}na@example.com",
                    "a\u{1}\u{80}na@example.com",
                    "ana@example.com \u{200b}",
                    "ａｎａ＠ｅｘａｍｐｌｅ．ｃｏｍ",
                    "ⓐ𝐧𝖆@example.com",
                ][..],
            ),
            ("李伟", &["李\u{200b}伟", "李\u{301}伟"][..]),
            ("ヒロ", &["ﾋﾛ", "ひろ"][..]),
            (
                "김민준",
                &["\u{1100}\u{1175}\u{11b7}\u{1106}\u{1175}\u{11ab}\u{110c}\u{116e}\u{11ab}"][..],
            ),
            ("артем", &["Артём", "арте\u{308}м"][..]),
            ("đạt", &["ĐẠT", "đa\u{323}t", "dat"][..]),
        ] {
            let apart: Vec<_> = spellings
                .iter()
                .filter(|spelling| login_key(spelling) != login_key(plain))
                .map(|spelling| spelling.escape_unicode().to_string())
                .collect();
            assert!(apart.is_empty(), "{plain} doesn't count as {apart:?}");
        }
    }

    #[test]
    fn logins_in_any_script_have_keys_of_their_own() {
        let mut logins = HashMap::from([(login_key(""), "")]);
        for login in [
            "ana",
            "李伟",
            "王芳",
            "ひろ",
            "さくら",
            "김민준",
            "이서연",
            "राम",
            "गीता",
            "สมชาย",
            "มาลี",
            "محمد",
            "فاطمة",
            "דוד",
            "שרה",
            "አበበ",
            "გიორგი",
            "🍣",
        ] {
            let other = logins.insert(login_key(login), login);
            assert_eq!(other, None, "{login}");
        }
    }
}
